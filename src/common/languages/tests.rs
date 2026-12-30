//! Direct front-end tests for accents, compound stress and word-boundary
//! metadata of Croatian, Serbian and Bosnian, through the front door of the
//! languages.

use std::sync::Arc;

use super::Frontend;
use crate::formant::phones::Accent::{self, Falling as F, Rising as R};
use crate::formant::phones::{Ph, Phone, needs_vowel_separation};
use crate::language::Language;
use crate::prosody::{ClauseKind, Utterance, split_at_breaks};
use crate::text::frontend::UserLexicon;
use crate::text::{Frontend as _, Punctuation};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

/// A clause read with letter names, the default.
fn read(frontend: &Frontend, text: &str) -> Utterance {
    frontend.process(&chars(text), Punctuation::Period, false)
}

/// The user's accent lexicon from its JSON.
fn user(json: &str) -> Option<Arc<UserLexicon>> {
    Some(UserLexicon::parse(json).0)
}

fn stressed_syllables(utterance: &Utterance) -> Vec<usize> {
    let stressed = utterance.phones.iter().filter(|phone| phone.nucleus && phone.stressed);
    stressed.filter_map(|phone| usize::try_from(phone.syllable).ok()).collect()
}

fn nuclei(utterance: &Utterance) -> Vec<Phone> {
    utterance.phones.iter().filter(|phone| phone.nucleus).copied().collect()
}

/// The nuclei of one word of the clause.
fn word_nuclei(utterance: &Utterance, word: u16) -> Vec<Phone> {
    utterance.phones.iter().filter(|phone| phone.nucleus && phone.word == word).copied().collect()
}

fn stressed_count(vowels: &[Phone]) -> usize {
    vowels.iter().filter(|phone| phone.stressed).count()
}

fn word_starts(utterance: &Utterance) -> usize {
    utterance.phones.iter().filter(|phone| phone.word_start).count()
}

fn last_word(utterance: &Utterance) -> u16 {
    utterance.phones.last().expect("the clause has phones").word
}

fn require_one_word(utterance: &Utterance, context: &str) {
    assert!(!utterance.phones.is_empty(), "{context}");
    assert!(utterance.phones[0].word_start, "{context}");
    assert_eq!(word_starts(utterance), 1, "{context}");
    for phone in &utterance.phones {
        assert_eq!(phone.word, 0, "{context}");
        assert_eq!(i32::from(phone.word_syllables), utterance.syllable_count, "{context}");
        assert_ne!(phone.ph, Ph::Sil, "{context}");
    }
}

/// The phones of a clause as text: words apart, ' before a stressed nucleus,
/// : after a long one.
fn phones_of(utterance: &Utterance) -> String {
    const NAMES: [&str; Ph::IPl as usize + 1] = [
        "_", "a", "e", "i", "o", "u", "@", "E", "O", "é", "ó", "ə", "w", "j", "v", "l", "lj", "m", "n", "nj", "ŋ", "r",
        "p", "b", "t", "d", "k", "g", "c", "dz", "č", "dž", "ć", "đ", "f", "s", "z", "š", "ž", "ś", "ź", "h", "ɣ", "y",
        "w̃", "j̃", "ɕ", "ʑ", "dz̪", "l", "l", "ɲ", "i",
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
        if phone.nucleus && phone.is_long {
            out.push(':');
        }
    }
    out
}

/// The three languages that share the words of these tests. The Croatian words
/// of October 2026 are read alike in Serbian and Bosnian since 2026-12-23
/// (ISSUES.md I-88), and all without the length after the accent since I-199.
const THREE: [Language; 3] = [Language::Croatian, Language::Serbian, Language::Bosnian];

/// Kolica to Dragojevic keep sourced accents in their ordinary forms
#[test]
fn kolica_to_dragojevic_keep_sourced_accents_in_their_ordinary_forms() {
    #[rustfmt::skip]
    let paradigms: &[(&[&str], usize, Accent, bool)] = &[
        (&["kolica", "kolicima", "Kolica", "KOLICA"], 1, R, true),
        (&["dubinsku", "dubinski", "dubinska", "dubinsko", "dubinskoga",
          "dubinskoj", "dubinskih", "dubinskima"], 0, R, false),
        (&["pogledati", "pogledat", "pogledam", "pogledamo", "pogledaju",
          "pogledaj", "pogledajte", "pogledao", "pogledala", "pogledali",
          "pogledah", "pogledavši", "pogledan"], 0, R, false),
        (&["doći", "dođem", "dođeš", "dođe", "dođemo", "dođete", "dođu"], 0, F, true),
        (&["dođi", "dođimo", "dođite", "dođoh", "dođosmo", "dođoste", "dođoše"], 0, R, true),
        (&["došao", "došla", "došlo", "došli", "došle", "došavši"], 0, R, false),
        (&["tiskara", "tiskare", "tiskari", "tiskaru", "tiskarom", "tiskarama"], 0, F, false),
        (&["podizanje", "podizanja", "podizanju", "podizanjem", "podizanjima",
          "podizati", "podižem", "podižu", "podiži", "podizao", "podizan"], 0, R, false),
        // HJP elèment; a Croatian tester: the bare word èlement, 2026-12-10
        // (ISSUES.md I-43), its other forms elemènti, 2026-12-15 (I-58)
        (&["element"], 0, R, false),
        (&["elementa", "elementu", "elementom", "elementi", "elemenata", "elementima"], 2, R, false),
        (&["stanje", "stanja", "stanju", "stanjem", "stanjima"], 0, R, true),
        (&["raspoloživ", "raspoloživa", "raspoloživo", "raspoloživu",
          "raspoloživi", "raspoloživoga", "raspoloživima"], 2, R, false),
        (&["raspoloživiji", "raspoloživijima"], 3, R, false),
        (&["Oliver", "Olivera", "Oliveru", "Oliverom"], 0, R, false),
        (&["Dragojević", "Dragojevića", "Dragojeviću", "Dragojevićem"], 0, F, false),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(forms, stress, tone, long_vowel) in paradigms {
            for &text in forms {
                let utterance = read(&frontend, text);
                assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
                let vowels = nuclei(&utterance);
                assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
                assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
                for (i, vowel) in vowels.iter().enumerate() {
                    assert!(i == stress || !vowel.is_long, "{language:?} {text}");
                }
                require_one_word(&utterance, text);
            }
        }
        // A name must work both at clause head and after another word.
        for (text, surname) in [("Oliver Dragojević", 3), ("Olivera Dragojevića", 4)] {
            let utterance = read(&frontend, text);
            let vowels = nuclei(&utterance);
            assert_eq!(stressed_syllables(&utterance), [0, surname], "{language:?} {text}");
            assert_eq!(vowels[0].accent, R, "{language:?} {text}");
            assert_eq!(vowels[surname].accent, F, "{language:?} {text}");
        }
        // Exact noun/adjective forms leave derivatives to their own rules
        // (elementaran has its own entry since 2026-12-11, I-51: ȅlementāran).
        assert_eq!(stressed_syllables(&read(&frontend, "elementaran")), [0]);
        assert_eq!(stressed_syllables(&read(&frontend, "raspoložiti")), [2]);
        // Ambiguous aspects and surname variants remain explicitly selectable.
        assert_eq!(stressed_syllables(&read(&frontend, "poglédati")), [1]);
        assert!(nuclei(&read(&frontend, "poglédati"))[1].is_long);
        assert_eq!(stressed_syllables(&read(&frontend, "Dragójević")), [1]);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"drag/o:jević"},{"verb":"pogl/e:d=a"}]}"#));
        assert_eq!(stressed_syllables(&read(&frontend, "Dragojević")), [1]);
        assert_eq!(stressed_syllables(&read(&frontend, "pogledati")), [1]);
    }
}

/// Collected Croatian words retain sourced accents through inflection
#[test]
fn collected_croatian_words_retain_sourced_accents_through_inflection() {
    #[rustfmt::skip]
    let paradigms: &[(&[&str], usize, Accent, bool)] = &[
        (&["ispuna", "ispune", "ispunu", "ispuno", "ispunom", "ispunama",
          "Ispuna", "ISPUNA"], 0, F, false),
        (&["hrvat", "Hrvat", "HRVAT"], 0, R, false),
        (&["hrvata", "Hrvata", "HRVATA", "Hrvatu", "Hrvatom", "Hrvati",
          "Hrvate", "Hrvatima"], 1, R, true),
        (&["vatrogasac", "vatrogasca", "vatrogascu", "vatrogascem", "vatrogasci",
          "vatrogasce", "vatrogascima", "Vatrogasci", "VATROGASCI"], 2, R, true),
        (&["vatrogasaca"], 1, R, false),
        (&["vatrogašče"], 0, F, false),
        (&["muškarac", "muškarca", "muškarcu", "muškarcem", "muškarci",
          "muškarce", "muškarcima", "Muškarci", "MUŠKARCI"], 1, R, true),
        // A Croatian tester, 2026-12-10 (ISSUES.md I-43): muškáraca
        (&["muškaraca"], 1, R, true),
        (&["muškarče"], 0, F, false),
        (&["policajac", "policajca", "policajcu", "policajcem", "policajci",
          "policajce", "policajcima", "Policajci", "POLICAJCI"], 2, R, true),
        (&["policajaca"], 1, R, false),
        (&["policajče"], 0, F, false),
        (&["nisam", "nisi", "nije", "nismo", "niste", "nisu", "Nisi", "NISI"], 0, R, true),
        // Listener's long i; case forms are an extension of that preference.
        (&["kafanica", "kafanice", "kafanici", "kafanicu", "kafanico",
          "kafanicom", "kafanicama", "Kafanica", "KAFANICA"], 2, R, true),
        (&["laganica", "laganice", "laganici", "laganicu", "laganico",
          "laganicom", "laganicama", "Laganica", "LAGANICA"], 2, R, true),
        // The noun must not swallow its verb's imperative or longer forms.
        (&["ispuni", "ispuniti", "ispunim", "ispunio", "ispunila"], 0, R, false),
        // Written accents still override dictionary and preferred readings.
        (&["ispúna"], 1, R, true),
        (&["nȉsi"], 0, F, false),
        (&["kȁfanica", "lȁganica"], 0, F, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(forms, stress, tone, long_vowel) in paradigms {
            for &text in forms {
                let utterance = read(&frontend, text);
                require_one_word(&utterance, text);
                assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
                let vowels = nuclei(&utterance);
                assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
                assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
                for vowel in &vowels {
                    assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
                }
            }
        }
    }
}

/// Collected accents survive phrases, homographs and user overrides
#[test]
fn collected_accents_survive_phrases_homographs_and_user_overrides() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, usize, Accent, bool)] = &[
        ("zubna ispuna", 1, 0, F, false), ("u ispuni", 1, 0, F, false),
        ("nema ispune", 1, 0, F, false), ("pet ispuna", 1, 0, F, false),
        ("Ispuni obrazac", 0, 0, R, false), ("Molim ispuni obrazac", 1, 0, R, false),
        ("jednog Hrvata", 1, 1, R, true), ("pet Hrvata", 1, 1, R, true),
        ("hrabri vatrogasci", 1, 2, R, true), ("pet vatrogasaca", 1, 1, R, false),
        ("ovi muškarci", 1, 1, R, true), ("pet muškaraca", 1, 1, R, true),
        ("ovi policajci", 1, 2, R, true), ("pet policajaca", 1, 1, R, false),
        ("ti nisi sam", 1, 0, R, true), ("zašto nisi došao", 1, 0, R, true),
        ("kafanica laganica", 0, 2, R, true), ("kafanica laganica", 1, 2, R, true),
        ("u kafanici", 1, 2, R, true), ("s laganicom", 1, 2, R, true),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(text, word, stress, tone, long_vowel) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // These shared verb forms must not fall through to the long -un rule
        // when the Croatian noun adds an imperative homograph.
        for language in [Language::Serbian, Language::Bosnian] {
            let other = Frontend::new(language);
            assert_eq!(stressed_syllables(&read(&other, "oni ispune obrazac"))[1], 2);
            assert_eq!(nuclei(&read(&other, "ispuni"))[0].accent, R);
        }
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"k^afanic*"},{"word":"n^isi"},{"word":"/ispuni"}]}"#));
        assert_eq!(stressed_syllables(&read(&frontend, "kafanica")), [0]);
        assert!(!nuclei(&read(&frontend, "nisi"))[0].is_long);
        assert_eq!(nuclei(&read(&frontend, "u ispuni"))[1].accent, R);
        assert_eq!(stressed_syllables(&read(&frontend, "kafaníca")), [2]);
    }
}

/// Drinks and cevap keep sourced Croatian accents through inflection
#[test]
fn drinks_and_cevap_keep_sourced_croatian_accents_through_inflection() {
    #[rustfmt::skip]
    let paradigms: &[(&[&str], usize, Accent, bool)] = &[
        (&["pivo", "piva", "pivu", "pivom", "pivima", "pive", "pivi", "pivama",
          "Pivo", "PIVA"], 0, F, true),
        (&["vino", "vina", "vinu", "vinom", "vinima", "Vino", "VINA"], 0, R, true),
        (&["sok", "Sok", "SOK"], 0, F, true),
        (&["soka", "soku", "sokom", "soče", "sokovi", "sokova", "sokove",
          "sokovima"], 0, F, false),
        (&["pelinkovac", "pelinkovca", "pelinkovcu", "pelinkovcem", "pelinkovci",
          "pelinkovce", "pelinkovcima", "pelinkovaca", "pelinkovče",
          "Pelinkovac", "PELINKOVAC"], 0, R, false),
        (&["medica", "medice", "medici", "medicu", "medico", "medicom", "medicama",
          "Medica", "MEDICA"], 0, R, false),
        (&["ćevap", "Ćevap", "ĆEVAP"], 0, R, false),
        (&["ćevapa", "ćevapu", "ćevapom", "ćevapi", "ćevape", "ćevapima",
          "Ćevapi", "ĆEVAPI"], 1, R, true),
        (&["ćevapčić", "ćevapčića", "ćevapčiću", "ćevapčićem", "ćevapčići",
          "ćevapčiće", "ćevapčićima", "Ćevapčići", "ĆEVAPČIĆI"], 1, R, false),
        // Nearby words must not inherit these noun accents.
        (&["medicina", "medicine"], 2, R, true),
        (&["medicinska"], 1, R, false),
        (&["sokak"], 0, R, false),
        (&["sokaka", "sokacima"], 1, R, true),
        // Explicit accents still take priority.
        (&["pìvo", "vìno", "sòkovi"], 0, R, false),
        (&["ćȅvap"], 0, F, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(forms, stress, tone, long_vowel) in paradigms {
            for &text in forms {
                let utterance = read(&frontend, text);
                require_one_word(&utterance, text);
                assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
                let vowels = nuclei(&utterance);
                assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
                assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
                for vowel in &vowels {
                    assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
                }
            }
        }
    }
}

/// Drink and food accents survive phrases and respect user overrides
#[test]
fn drink_and_food_accents_survive_phrases_and_respect_user_overrides() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, usize, Accent, bool)] = &[
        ("čaša piva", 1, 0, F, true), ("dvije pive", 1, 0, F, true),
        ("čaša vina", 1, 0, R, true), ("tri vina", 1, 0, R, true),
        ("pijem sok", 1, 0, F, true), ("čaša soka", 1, 0, F, false),
        ("pet sokova", 1, 0, F, false), ("o sokovima", 1, 0, F, false),
        ("čaša pelinkovca", 1, 0, R, false), ("s medicom", 1, 0, R, false),
        ("jedan ćevap", 1, 0, R, false), ("pet ćevapa", 1, 1, R, true),
        ("s ćevapima", 1, 1, R, true), ("pet ćevapčića", 1, 1, R, false),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(text, word, stress, tone, long_vowel) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"p/iv*"},{"word":"ć^evap"}]}"#));
        assert_eq!(nuclei(&read(&frontend, "piva"))[0].accent, R);
        assert!(!nuclei(&read(&frontend, "piva"))[0].is_long);
        assert_eq!(nuclei(&read(&frontend, "ćevap"))[0].accent, F);
        assert_eq!(nuclei(&read(&frontend, "pȋva"))[0].accent, F);
        assert!(nuclei(&read(&frontend, "pȋva"))[0].is_long);
    }
}

/// Vowels at word boundaries get a separation cue
#[test]
fn vowels_at_word_boundaries_get_a_separation_cue() {
    let frontend = Frontend::new(Language::Croatian);
    let boundaries = |text: &str| {
        let utterance = read(&frontend, text);
        utterance.phones.windows(2).filter(|pair| needs_vowel_separation(&pair[0], &pair[1])).count()
    };
    assert_eq!(boundaries("video uradak"), 1);
    assert_eq!(boundaries("moju ulicu"), 1);
    assert_eq!(boundaries("vidio ih"), 1); // also before an unstressed clitic
    assert_eq!(boundaries("ja i ona"), 2);
    assert_eq!(boundaries("njoj i njenom"), 1); // existing /j/ cue
    for left in "aeiou".chars() {
        for right in "aeiou".chars() {
            assert_eq!(boundaries(&format!("man{left} {right}lana")), 1, "{left} {right}");
            assert_eq!(boundaries(&format!("man{left}{right}lana")), 0, "{left}{right}");
        }
    }
    assert_eq!(boundaries("video"), 0);
    assert_eq!(boundaries("moju kuću"), 0);
    assert_eq!(boundaries("dobar uradak"), 0);
    assert_eq!(boundaries("moja jabuka"), 0);
    assert_eq!(boundaries("tifloasistent"), 0); // joined compound components
    assert_eq!(boundaries("krv ulazi"), 0); // syllabic r is not vowel hiatus
}

/// Svetac and hope verbs retain sourced accents across their paradigms
#[test]
fn svetac_and_hope_verbs_retain_sourced_accents_across_their_paradigms() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("svetac", 0, R, true), ("Svetac", 0, R, true), ("SVETAC", 0, R, true),
        ("sveci", 0, R, true), ("sveca", 0, R, true), ("svecu", 0, R, true),
        ("svecem", 0, R, true), ("svece", 0, R, true), ("svecima", 0, R, true),
        ("svetci", 0, R, true), ("svetca", 0, R, true), ("svetcu", 0, R, true),
        ("svetcem", 0, R, true), ("svetce", 0, R, true), ("svetcima", 0, R, true),
        ("sveče", 0, F, true), ("svetče", 0, F, true), ("svetaca", 0, F, true),
        ("nadati", 0, R, true), ("Nadati", 0, R, true), ("NADATI", 0, R, true),
        ("nadat", 0, R, true), ("nadao", 0, R, true), ("nadala", 0, R, true),
        ("nadalo", 0, R, true), ("nadali", 0, R, true), ("nadale", 0, R, true),
        ("nadaju", 0, R, true), ("nadajući", 0, R, true), ("nadah", 0, R, true),
        ("nadam", 0, F, true), ("nadaš", 0, F, true), ("nadamo", 0, F, true),
        ("nadate", 0, F, true), ("nadaj", 0, F, true), ("nadajmo", 0, F, true),
        ("nadajte", 0, F, true), ("nada", 0, R, true), ("nade", 0, R, true),
        ("nadi", 0, R, true), ("nadu", 0, R, true), ("nadom", 0, R, true),
        ("nadama", 0, R, true),
        ("ponadati", 1, R, true), ("Ponadati", 1, R, true),
        ("ponadat", 1, R, true), ("ponadao", 1, R, true), ("ponadala", 1, R, true),
        ("ponadalo", 1, R, true), ("ponadali", 1, R, true), ("ponadale", 1, R, true),
        ("PONADALI", 1, R, true), ("ponadaju", 1, R, true), ("ponadavši", 1, R, true),
        ("ponadah", 1, R, true), ("ponadasmo", 1, R, true), ("ponadaste", 1, R, true),
        ("ponadam", 0, R, false), ("ponadaš", 0, R, false), ("ponada", 0, R, false),
        ("ponadamo", 0, R, false), ("ponadate", 0, R, false),
        ("ponadaj", 0, R, false), ("ponadajmo", 0, R, false), ("ponadajte", 0, R, false),
        ("svȅtac", 0, F, false), ("nàdati", 0, R, false), ("pònadali", 0, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            require_one_word(&utterance, text);
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            for vowel in &vowels {
                assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
            }
        }
    }
}

/// Nada distinguishes the noun from the reflexive verb and respects overrides
#[test]
fn nada_distinguishes_the_noun_from_the_reflexive_verb_and_respects_overrides() {
    for language in THREE {
        let mut frontend = Frontend::new(language);
        let word_accent = |reader: &Frontend, text: &str, word: u16| {
            let utterance = read(reader, text);
            utterance.phones.iter().find(|p| p.word == word && p.stressed).map_or(Accent::None, |p| p.accent)
        };
        assert_eq!(word_accent(&frontend, "nada se", 0), F);
        assert_eq!(word_accent(&frontend, "Nada se uspjehu", 0), F);
        assert_eq!(word_accent(&frontend, "on se nada", 2), F);
        assert_eq!(word_accent(&frontend, "moja nada", 1), R);
        assert_eq!(word_accent(&frontend, "Nada se nadala", 0), R);
        assert_eq!(word_accent(&frontend, "nada se pojavila", 0), R);
        assert_eq!(word_accent(&frontend, "náda se", 0), R);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"n/a:da"},{"word":"sv^etac"},{"verb":"p^onad=a"}]}"#));
        assert_eq!(word_accent(&frontend, "nada se", 0), R);
        assert!(!nuclei(&read(&frontend, "svetac"))[0].is_long);
        assert_eq!(stressed_syllables(&read(&frontend, "ponadali")), [0]);
    }
}

/// Ostarjeti forms keep initial rising stress and a short a
#[test]
fn ostarjeti_forms_keep_initial_rising_stress_and_a_short_a() {
    for language in THREE {
        let frontend = Frontend::new(language);
        // ŠR explicitly lists òstarīm, òstarē, òstari, òstarjeh, òstario,
        // òstarjela/òstarjelo/òstarjeli. Check the remaining regular forms too.
        let forms: &[&str] = &[
            "ostare",
            "Ostare",
            "OSTARE",
            "ostarim",
            "ostariš",
            "ostari",
            "ostarimo",
            "ostarite",
            "ostarjeti",
            "ostarjet",
            "ostariti",
            "ostarit",
            "ostario",
            "ostarjela",
            "ostarjelo",
            "ostarjeli",
            "ostarjele",
            "ostarila",
            "ostarilo",
            "ostarili",
            "ostarile",
            "ostarjeh",
            "ostarje",
            "ostarjesmo",
            "ostarjeste",
            "ostarješe",
            "ostarjevši",
            "ostarih",
            "ostarismo",
            "ostariste",
            "ostariše",
            "ostarivši",
        ];
        for &text in forms {
            let utterance = read(&frontend, text);
            require_one_word(&utterance, text);
            assert_eq!(stressed_syllables(&utterance), [0], "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert!(vowels.len() >= 3, "{language:?} {text}");
            assert_eq!(vowels[0].accent, R, "{language:?} {text}");
            assert!(!vowels[0].is_long, "{language:?} {text}");
            assert_eq!(vowels[1].ph, Ph::A, "{language:?} {text}");
            assert!(!vowels[1].stressed, "{language:?} {text}");
            assert!(!vowels[1].is_long, "{language:?} {text}");
        }
        // The correction also applies away from clause head and keeps explicit
        // user-supplied accents authoritative.
        let phrase = nuclei(&read(&frontend, "oni ostare"));
        assert!(phrase[2].stressed);
        assert_eq!(phrase[2].accent, R);
        assert!(!phrase[3].stressed);
        assert!(!phrase[3].is_long);
        let explicit_accent = nuclei(&read(&frontend, "ostáre"));
        assert!(explicit_accent[1].stressed);
        assert!(explicit_accent[1].is_long);
    }
}

/// Collected Croatian accents retain quantity tone and inflection
#[test]
fn collected_croatian_accents_retain_quantity_tone_and_inflection() {
    // Školski rječnik principal forms; source choices and inferred
    // inflections are documented in docs/formant.md (12 October 2026).
    #[rustfmt::skip]
    let cases: &[(&str, i32, usize, Accent, bool)] = &[
        ("razlikujemo", 5, 0, R, true), ("Razlikujemo", 5, 0, R, true),
        ("razlikujem", 4, 0, R, true), ("razlikuješ", 4, 0, R, true),
        ("razlikuje", 4, 0, R, true), ("razlikujete", 5, 0, R, true),
        ("razlikuju", 4, 0, R, true), ("razlikujući", 5, 0, R, true),
        ("razlikuj", 3, 0, R, true), ("razlikujmo", 4, 0, R, true),
        ("razlikujte", 4, 0, R, true), ("razlikovati", 5, 0, R, true),
        ("razlikovao", 5, 0, R, true), ("razlikovala", 5, 0, R, true),
        ("razlikovali", 5, 0, R, true), ("razlikovan", 4, 0, R, true),
        ("razlikovanima", 6, 0, R, true), ("razlikovanje", 5, 0, R, true),
        ("apsurdni", 3, 0, R, false), ("Apsurdni", 3, 0, R, false),
        ("apsurdan", 3, 0, R, false), ("apsurdna", 3, 0, R, false),
        ("apsurdno", 3, 0, R, false), ("apsurdne", 3, 0, R, false),
        ("apsurdnu", 3, 0, R, false), ("apsurdnog", 3, 0, R, false),
        ("apsurdnoga", 4, 0, R, false), ("apsurdnoj", 3, 0, R, false),
        ("apsurdnome", 4, 0, R, false), ("apsurdnima", 4, 0, R, false),
        ("apsurdniji", 4, 1, R, false), ("apsurdnijima", 5, 1, R, false),
        ("najapsurdniji", 5, 2, R, false),
        ("društvo", 2, 0, R, true), ("Društvo", 2, 0, R, true),
        ("društva", 2, 0, R, true), ("društvu", 2, 0, R, true),
        ("društvom", 2, 0, R, true), ("društvima", 3, 0, R, true),
        ("društava", 3, 0, F, true), ("drùštvo", 2, 0, R, false),
        ("VIŠEDNEVNI", 4, 0, F, false), ("višèdnevni", 4, 1, R, false),
        ("višemjesečni", 5, 1, R, false), ("petodnevni", 4, 1, R, false),
        ("višednevnog", 4, 0, F, false), ("Višednevnog", 4, 0, F, false),
        ("višednevni", 4, 0, F, false), ("višednevna", 4, 0, F, false),
        ("višednevno", 4, 0, F, false), ("višednevnoga", 5, 0, F, false),
        ("višednevnoj", 4, 0, F, false), ("višednevnima", 5, 0, F, false),
        ("sposobnosti", 4, 1, R, true), ("Sposobnosti", 4, 1, R, true),
        ("sposobnost", 3, 1, R, true), ("sposobnošću", 4, 1, R, true),
        ("sposobnostima", 5, 1, R, true),
        // Listener's initial stress; written accents retain the ŠR/HJP form.
        ("pojedine", 4, 0, F, false), ("Pojedine", 4, 0, F, false),
        ("pojedini", 4, 0, F, false), ("pojedina", 4, 0, F, false),
        ("pojedino", 4, 0, F, false), ("pojedinu", 4, 0, F, false),
        ("pojedinoga", 5, 0, F, false), ("pojedinomu", 5, 0, F, false),
        ("pojedinoj", 4, 0, F, false), ("pojedinih", 4, 0, F, false),
        ("pojedinima", 5, 0, F, false), ("POJEDINI", 4, 0, F, false),
        ("pojèdini", 4, 1, R, false),
        // HJP pojedínac; a Croatian tester, 2026-12-10: pojedínci
        ("pojedinac", 4, 2, R, true), ("pojedinca", 4, 2, R, true),
        ("vještinu", 3, 1, R, false), ("Vještinu", 3, 1, R, false),
        ("vještina", 3, 1, R, false), ("vještine", 3, 1, R, false),
        ("vještini", 3, 1, R, false), ("vještinom", 3, 1, R, false),
        ("vještinama", 4, 1, R, false),
        ("prvenstveno", 4, 1, R, false), ("Prvenstveno", 4, 1, R, false),
        ("jugoslavija", 5, 2, R, true), ("Jugoslavija", 5, 2, R, true),
        ("JUGOSLAVIJA", 5, 2, R, true), ("Jugoslavije", 5, 2, R, true),
        ("Jugoslaviji", 5, 2, R, true), ("Jugoslaviju", 5, 2, R, true),
        ("Jugoslavijo", 5, 2, R, true), ("Jugoslavijom", 5, 2, R, true),
        ("jugoslavijom", 5, 2, R, true),
        ("žal", 1, 0, F, true), ("Žal", 1, 0, F, true),
        ("ŽAL", 1, 0, F, true),
        ("žala", 2, 0, F, true), ("žalu", 2, 0, F, true),
        ("žalom", 2, 0, F, true), // default regret reading
        ("žála", 2, 0, R, true), ("žálu", 2, 0, R, true),
        ("žálom", 2, 0, R, true), // explicitly supplied shore reading
        ("žalovi", 3, 0, R, true), ("žalova", 3, 0, R, true),
        ("žalove", 3, 0, R, true), ("žalovima", 4, 0, R, true),
        ("ulaganje", 4, 1, R, true), ("Ulaganje", 4, 1, R, true),
        ("ulaganja", 4, 1, R, true), ("ulaganju", 4, 1, R, true),
        ("ulaganjem", 4, 1, R, true), ("ulaganjima", 5, 1, R, true),
        ("vrag", 1, 0, F, true), ("Vrag", 1, 0, F, true),
        ("vraga", 2, 0, F, true), ("vragu", 2, 0, F, true),
        ("vraže", 2, 0, F, true), ("vragom", 2, 0, F, true),
        ("vragovi", 3, 0, F, false), ("vragova", 3, 0, F, false),
        ("vragove", 3, 0, F, false), ("vragovima", 4, 0, F, false),
        ("vrazi", 2, 0, F, true),
        ("mrak", 1, 0, F, true), ("Mrak", 1, 0, F, true),
        ("mraka", 2, 0, F, true), ("mraku", 2, 0, F, true),
        ("mrakom", 2, 0, F, true),
        ("mrakovi", 3, 0, F, false), ("mrakova", 3, 0, F, false),
        ("mrakove", 3, 0, F, false), ("mrakovima", 4, 0, F, false),
        ("mraci", 2, 0, F, true),
        ("zrak", 1, 0, F, true), ("Zrak", 1, 0, F, true),
        ("zraka", 2, 0, F, true), ("zraku", 2, 0, F, true),
        ("zrakom", 2, 0, F, true),
        ("zrake", 2, 0, F, false), ("zraci", 2, 0, F, false),
        ("zrako", 2, 0, F, false), ("zrakama", 3, 0, F, false),
        ("rastegnuti", 4, 1, R, true), ("rastegni", 3, 1, R, true),
        ("rastegnimo", 4, 1, R, true), ("rastegnite", 4, 1, R, true),
        ("rastegnuo", 4, 1, R, true), ("rastegnula", 4, 1, R, true),
        ("rastegnuli", 4, 1, R, true), ("rastegnuh", 3, 1, R, true),
        ("rastegnuvši", 4, 1, R, true),
        ("rastegnem", 3, 0, R, false), ("rastegneš", 3, 0, R, false),
        ("rastegne", 3, 0, R, false), ("rastegnemo", 4, 0, R, false),
        ("rastegnete", 4, 0, R, false), ("rastegnu", 3, 0, R, false),
        ("rastegnut", 3, 0, R, false), ("rastegnuta", 4, 0, R, false),
        ("rastegnutima", 5, 0, R, false),
        ("protegnuti", 4, 1, R, true), ("protegni", 3, 1, R, true),
        ("protegnimo", 4, 1, R, true), ("protegnite", 4, 1, R, true),
        ("protegnuo", 4, 1, R, true), ("protegnula", 4, 1, R, true),
        ("protegnuli", 4, 1, R, true), ("protegnuh", 3, 1, R, true),
        ("protegnuvši", 4, 1, R, true),
        ("protegnem", 3, 0, R, false), ("protegneš", 3, 0, R, false),
        ("protegne", 3, 0, R, false), ("protegnemo", 4, 0, R, false),
        ("protegnete", 4, 0, R, false), ("protegnu", 3, 0, R, false),
        ("protegnut", 3, 0, R, false), ("protegnuta", 4, 0, R, false),
        ("protegnutima", 5, 0, R, false),
        ("pošiljatelj", 4, 1, R, false), ("Pošiljatelj", 4, 1, R, false),
        ("pošiljatelja", 5, 1, R, false), ("pošiljatelju", 5, 1, R, false),
        ("pošiljateljem", 5, 1, R, false), ("pošiljatelji", 5, 1, R, false),
        ("pošiljatelje", 5, 1, R, false), ("pošiljateljima", 6, 1, R, false),
        ("zvučna", 2, 0, R, true), ("zvučan", 2, 0, F, true),
        ("zvučno", 2, 0, F, true), ("zvučni", 2, 0, F, true),
        ("zvučnoga", 3, 0, F, true), ("zvučnima", 3, 0, F, true),
        ("zvučniji", 3, 0, R, false), ("zvučnijima", 4, 0, R, false),
        ("zvȗčna", 2, 0, F, true), // explicitly requested definite form
        ("anketa", 3, 1, R, false), ("Anketa", 3, 1, R, false),
        ("ankete", 3, 1, R, false), ("anketi", 3, 1, R, false),
        ("anketu", 3, 1, R, false), ("anketom", 3, 1, R, false),
        ("anketama", 4, 1, R, false),
        ("zategnuti", 4, 1, R, true), ("zategni", 3, 1, R, true),
        ("zategnite", 4, 1, R, true), ("zategnimo", 4, 1, R, true),
        ("zategnuo", 4, 1, R, true), ("zategnula", 4, 1, R, true),
        ("zategnuli", 4, 1, R, true), ("zategnuh", 3, 1, R, true),
        ("zategnuvši", 4, 1, R, true),
        ("zategnem", 3, 0, R, false), ("zategneš", 3, 0, R, false),
        ("zategne", 3, 0, R, false), ("zategnemo", 4, 0, R, false),
        ("zategnete", 4, 0, R, false), ("zategnu", 3, 0, R, false),
        ("zategnut", 3, 0, R, false), ("zategnuta", 4, 0, R, false),
        ("zategnutim", 4, 0, R, false), ("zategnutima", 5, 0, R, false),
        ("zategao", 4, 0, R, false), ("zategla", 3, 0, R, false),
        ("zategli", 3, 0, R, false),
        ("kriva", 2, 0, R, true), ("kriv", 1, 0, F, true),
        ("krivo", 2, 0, F, true), ("krivi", 2, 0, F, true),
        ("krivoga", 3, 0, F, true), ("krivima", 3, 0, F, true),
        ("krivlji", 2, 0, F, false), ("krivljima", 3, 0, F, false),
        ("krȋva", 2, 0, F, true),
        ("Drina", 2, 0, R, true), ("Drine", 2, 0, R, true),
        ("Drini", 2, 0, R, true), ("Drinu", 2, 0, R, true),
        ("Drinom", 2, 0, R, true),
        ("kriminalac", 4, 2, R, true), ("kriminalca", 4, 2, R, true),
        ("kriminalcu", 4, 2, R, true), ("kriminalcem", 4, 2, R, true),
        ("kriminalci", 4, 2, R, true), ("kriminalce", 4, 2, R, true),
        ("kriminalcima", 5, 2, R, true), ("kriminalče", 4, 0, F, false),
        ("kriminalaca", 5, 1, R, false),
        ("dosije", 3, 1, R, false), ("Dosije", 3, 1, R, false),
        ("dosijea", 4, 2, R, false), ("dosijeu", 4, 2, R, false),
        ("dosijeom", 4, 2, R, false), ("dosijei", 4, 2, R, false),
        ("dosijee", 4, 2, R, false), ("dosijeima", 5, 2, R, false),
        ("očajnički", 4, 0, F, false), ("očajnička", 4, 0, F, false),
        ("očajničkog", 4, 0, F, false), ("očajničkima", 5, 0, F, false),
        ("ispraviti", 4, 0, R, false), ("ispravim", 3, 0, R, false),
        ("isprave", 3, 0, R, false), ("ispravite", 4, 0, R, false),
        ("ispravio", 4, 0, R, false), ("ispravila", 4, 0, R, false),
        ("ispravljen", 3, 0, R, false), ("ispravljenima", 5, 0, R, false),
        ("budućnost", 3, 1, R, true), ("budućnosti", 4, 1, R, true),
        ("budućnošću", 4, 1, R, true), ("budućnostima", 5, 1, R, true),
        ("razočaranja", 5, 3, R, true), ("razočaranje", 5, 3, R, true),
        ("razočaranju", 5, 3, R, true), ("razočaranjem", 5, 3, R, true),
        ("razočaranjima", 6, 3, R, true),
        ("pomislio", 4, 0, R, false), ("pomislila", 4, 0, R, false),
        ("pomislili", 4, 0, R, false), ("pomisliti", 4, 0, R, false),
        ("pomislim", 3, 0, R, false), ("pomislite", 4, 0, R, false),
        ("postoji", 3, 0, R, true), ("postojati", 4, 0, R, true),
        ("postojim", 3, 0, R, true), ("postojimo", 4, 0, R, true),
        ("postojite", 4, 0, R, true), ("postoje", 3, 0, R, true),
        ("postoj", 2, 0, R, true), ("postojte", 3, 0, R, true),
        ("postojao", 4, 0, R, true), ("postojali", 4, 0, R, true),
        ("postojeći", 4, 0, R, true), ("postojanje", 4, 0, R, true),
        ("viri", 2, 0, R, true), ("viriti", 3, 0, R, true),
        ("virim", 2, 0, R, true), ("vire", 2, 0, R, true),
        ("virite", 3, 0, R, true), ("virio", 3, 0, R, true),
        ("vireći", 3, 0, R, true), ("virenje", 3, 0, R, true),
        ("vir", 1, 0, F, true), ("vira", 2, 0, F, true),
        ("viru", 2, 0, F, true), ("virom", 2, 0, F, true),
        ("virovi", 3, 0, F, false), ("virovima", 4, 0, F, false),
        ("sunce", 2, 0, F, true), ("Sunce", 2, 0, F, true),
        ("sunca", 2, 0, F, true), ("suncu", 2, 0, F, true),
        ("suncem", 2, 0, F, true), ("suncima", 3, 0, F, true),
        ("sunaca", 3, 0, F, false),
        ("noć", 1, 0, F, true), ("noći", 2, 0, F, false),
        ("noću", 2, 0, F, false), ("noćima", 3, 0, R, false),
        ("trud", 1, 0, F, true), ("truda", 2, 0, R, true),
        ("trudu", 2, 0, R, true), ("trudom", 2, 0, R, true),
        ("trudovi", 3, 0, R, true), ("trudova", 3, 0, R, true),
        ("trudovima", 4, 0, R, true), ("trudima", 3, 0, R, true),
        ("povucite", 4, 1, R, true), ("povuci", 3, 1, R, true),
        ("povucimo", 4, 1, R, true), ("povući", 3, 0, R, false),
        ("povukao", 4, 0, R, false), ("povukli", 3, 0, R, false),
        ("povukavši", 4, 0, R, false), ("povučem", 3, 1, R, true),
        ("povučete", 4, 1, R, true), ("povuku", 3, 1, R, true),
        ("povukoh", 3, 1, R, true), ("povučen", 3, 1, R, false),
        ("povučena", 4, 1, R, false), ("povučenima", 5, 1, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, syllables, stress, tone, long_vowel) in cases {
            // višemjèsečnī in the Serbian dictionary, a rule of its own there
            if text == "višemjesečni" && language != Language::Croatian {
                continue;
            }
            let utterance = read(&frontend, text);
            assert_eq!(utterance.syllable_count, syllables, "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            for vowel in &vowels {
                assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
            }
        }
        // Noun corrections must not lengthen homographic verbal forms.
        assert!(!nuclei(&read(&frontend, "žali"))[0].is_long);
        assert!(!nuclei(&read(&frontend, "žale"))[0].is_long);
    }
}

/// Vir and noc case cues preserve length and user accents
#[test]
fn vir_and_noc_case_cues_preserve_length_and_user_accents() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, Accent, bool)] = &[
        ("u viru", 1, R, true), ("o dubokom viru", 2, R, true),
        ("prema viru", 1, F, true), ("iz vira", 1, F, true),
        ("dvije noći", 1, F, false), ("tijekom noći", 1, F, false),
        ("pet noći", 1, R, false), ("nekoliko noći", 1, R, false),
        ("pet dugih noći", 2, R, false), ("u noći", 1, R, false),
        ("o toj dugoj noći", 3, R, false), ("prema noći", 1, F, false),
        ("u vȋru", 1, F, true), ("pet nȍći", 1, F, false),
        ("o nȏći", 1, F, true),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, tone, long_vowel) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert!(vowels[0].stressed, "{language:?} {text}");
            assert_eq!(vowels[0].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[0].is_long, long_vowel, "{language:?} {text}");
        }
        let mut custom = Frontend::new(language);
        custom.set_user_lexicon(user(
            r#"{"entries":[{"word":"v^i:ru"},{"word":"n^o:ći"},{"word":"p^ostoji"},{"verb":"pov/uc=e"}]}"#,
        ));
        assert_eq!(nuclei(&read(&custom, "u viru"))[1].accent, F);
        assert_eq!(nuclei(&read(&custom, "pet noći"))[1].accent, F);
        assert!(nuclei(&read(&custom, "pet noći"))[1].is_long);
        assert_eq!(nuclei(&read(&custom, "postoji"))[0].accent, F);
        assert!(!nuclei(&read(&custom, "povucite"))[1].is_long);
        assert!(nuclei(&read(&frontend, "pòvucite"))[0].stressed);
        let mut stem = Frontend::new(language);
        stem.set_user_lexicon(user(r#"{"entries":[{"word":"n^o:ć*"},{"word":"p^ovuc*"}]}"#));
        assert_eq!(nuclei(&read(&stem, "pet noći"))[1].accent, F);
        assert!(nuclei(&read(&stem, "pet noći"))[1].is_long);
        assert!(nuclei(&read(&stem, "povucite"))[0].stressed);
        assert!(nuclei(&read(&stem, "povúcite"))[1].stressed);
        // Within user entries, exact words beat stems, which beat verbs.
        stem.set_user_lexicon(user(r#"{"entries":[{"word":"pov/u:ci"},{"word":"p^ovuc*"},{"verb":"pov/uc=e"}]}"#));
        assert!(nuclei(&read(&stem, "povuci"))[1].is_long);
        assert_eq!(nuclei(&read(&stem, "povucite"))[0].accent, F);
        // Existing shared nȏć remains long in the other voices as well.
        for language in [Language::Serbian, Language::Bosnian] {
            assert!(nuclei(&read(&Frontend::new(language), "noć"))[0].is_long);
        }
    }
}

/// Pacijentima through dusa retain sourced accents and inflections
#[test]
fn pacijentima_through_dusa_retain_sourced_accents_and_inflections() {
    #[rustfmt::skip]
    let cases: &[(&str, i32, usize, Accent, bool)] = &[
        ("pacijentima", 5, 1, R, false), ("pacijent", 3, 1, R, false),
        ("pacijenta", 4, 1, R, false), ("pacijenata", 5, 1, R, false),
        ("veseli", 3, 0, F, false), ("veseo", 3, 0, F, false),
        ("vesela", 3, 0, F, false), ("veseloga", 4, 0, F, false),
        ("veselima", 4, 0, F, false), ("veseliji", 4, 1, R, false),
        ("veseliti", 4, 1, R, false), ("veselimo", 4, 1, R, false),
        // HJP's zȃštita since 2026-12-17 (a Croatian tester, I-76); it was
        // Školski rječnik's zàštita
        ("zaštita", 3, 0, F, true), ("zaštite", 3, 0, F, true),
        ("zaštitom", 3, 0, F, true), ("zaštitama", 4, 0, F, true),
        ("posjekotina", 5, 2, R, false), ("posjekotine", 5, 2, R, false),
        ("posjekotinom", 5, 2, R, false), ("posjekotinama", 6, 2, R, false),
        ("nepravilnosti", 5, 2, R, true), ("nepravilnost", 4, 2, R, true),
        ("nepravilnošću", 5, 2, R, true), ("nepravilnostima", 6, 2, R, true),
        ("nježno", 2, 0, F, true), ("nježan", 2, 0, F, true),
        ("nježna", 2, 0, R, true), ("nježni", 2, 0, F, true),
        ("nježniji", 3, 0, R, false),
        ("poliklinika", 5, 2, R, false), ("poliklinike", 5, 2, R, false),
        ("poliklinici", 5, 2, R, false), ("poliklinikama", 6, 2, R, false),
        ("cedevita", 4, 2, R, false), ("Cedevita", 4, 2, R, false),
        ("Cedevite", 4, 2, R, false), ("Cedevitom", 4, 2, R, false),
        ("dostojanstvo", 4, 2, R, false), ("dostojanstva", 4, 2, R, false),
        ("dostojanstvom", 4, 2, R, false), ("dostojanstvima", 5, 2, R, false),
        ("gladan", 2, 0, F, true), ("gladna", 2, 0, R, true),
        ("gladno", 2, 0, F, true), ("gladni", 2, 0, F, true),
        ("gladnijima", 4, 0, R, false),
        ("glad", 1, 0, F, true), ("gladi", 2, 0, F, true),
        ("glađu", 2, 0, F, true),
        ("dana", 2, 0, F, true), ("dan", 1, 0, F, true),
        ("danu", 2, 0, F, true), ("danima", 3, 0, F, true),
        ("bića", 2, 0, R, true),
        ("bićima", 3, 0, R, true),
        ("dijeta", 3, 1, R, true), ("dijeti", 3, 1, R, true),
        ("dijetom", 3, 1, R, true), ("dijetama", 4, 1, R, true),
        ("dijete", 2, 0, R, true), // preserve the default child reading
        ("duša", 2, 0, R, true), ("duši", 2, 0, F, true),
        ("dušu", 2, 0, F, true), ("dušo", 2, 0, F, true),
        ("duše", 2, 0, F, true), ("dušom", 2, 0, R, true),
        ("dušama", 3, 0, R, true),
        // User-confirmed female name and middle syllable; length remains
        // provisional. The short rising rendering is an explicit policy.
        ("Dženana", 3, 1, R, false), ("Dženane", 3, 1, R, false),
        ("Dženani", 3, 1, R, false), ("Dženanu", 3, 1, R, false),
        ("Dženanom", 3, 1, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, syllables, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(utterance.syllable_count, syllables, "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            for vowel in &vowels {
                assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
            }
        }
    }
}

/// Health list homographs use bounded cues and preserve overrides
#[test]
fn health_list_homographs_use_bounded_cues_and_preserve_overrides() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, usize, Accent, bool)] = &[
        ("veseli ljudi", 0, 0, F, false), ("Oni su veseli", 2, 0, F, false),
        ("te vesele žene", 1, 0, F, false), ("s veselim ljudima", 1, 0, F, false),
        ("to me veseli", 2, 1, R, false), ("Veseli me", 0, 1, R, false),
        ("veselim se", 0, 1, R, false), ("vesele se", 0, 1, R, false),
        ("svakog dana", 1, 0, F, true), ("dva dana", 1, 0, F, true),
        ("tri dana", 1, 0, F, true), ("pet dana", 1, 0, R, true),
        ("nekoliko dana", 1, 0, R, true), ("tjedan dana", 1, 0, R, true),
        ("pet dugih dana", 2, 0, R, true), ("od dana", 1, 0, F, true),
        ("o danu", 1, 0, R, true), ("o tom danu", 2, 0, R, true),
        ("prema danu", 1, 0, F, true),
        ("bez duše", 1, 0, R, true), ("iz dubine duše", 2, 0, R, true),
        ("mirne duše", 1, 0, R, true), ("dvije duše", 1, 0, F, true),
        ("mrtve duše", 1, 0, F, true), ("na duši", 1, 0, F, true),
        ("više zaštita", 1, 0, F, true), ("ta zaštita", 1, 0, F, true),
        ("pet dȃna", 1, 0, F, true), ("o dȃnu", 1, 0, F, true),
        ("to me vȅseli", 2, 0, F, false), ("vesèli ljudi", 0, 1, R, false),
        ("bez dȗše", 1, 0, F, true), ("više zàštita", 1, 0, R, false),
        ("Dženána", 0, 1, R, true),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, stress, tone, long_vowel) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        let mut custom = Frontend::new(language);
        custom.set_user_lexicon(user(r#"{"entries":[{"word":"v^eseli"},{"word":"d^a:na"},{"word":"d^a:nu"},{"word":"d^u:še"},{"word":"z/aštita"},{"word":"džen/a:na"}]}"#));
        assert!(nuclei(&read(&custom, "veseli se"))[0].stressed);
        assert_eq!(nuclei(&read(&custom, "pet dana"))[1].accent, F);
        assert_eq!(nuclei(&read(&custom, "o danu"))[1].accent, F);
        assert_eq!(nuclei(&read(&custom, "bez duše"))[1].accent, F);
        assert_eq!(nuclei(&read(&custom, "više zaštita"))[2].accent, R);
        assert!(nuclei(&read(&custom, "Dženana"))[1].is_long);
        // It is only a name, so it is read in any case (ISSUES.md I-36; until
        // 2026-12-09 with a capital only)
        assert!(nuclei(&read(&frontend, "dženana"))[1].stressed);
        assert!(nuclei(&read(&frontend, "DŽENANA"))[1].stressed);
    }
}

/// Croatian tiflo compounds have two stresses within one word
#[test]
fn croatian_tiflo_compounds_have_two_stresses_within_one_word() {
    // The user explicitly requested independent accents for both components,
    // including established compounds that dictionaries accent as one unit.
    #[rustfmt::skip]
    let cases: &[(&str, i32, usize)] = &[
        ("tiflonova", 4, 2),
        ("TifloNova", 4, 2),
        ("TIFLONOVA", 4, 2),
        ("Tiflonove", 4, 2),
        ("tiflonovom", 4, 2),
        ("tiflotehnika", 5, 2),
        ("tiflotehnici", 5, 2),
        ("tiflotehnikama", 6, 2),
        ("tiflolog", 3, 2),
        ("tiflologija", 5, 2),
        ("tiflopedagogija", 7, 4),
        // A productive component can carry its syllable on r rather than a vowel.
        ("tifloprst", 3, 2),
    ];
    let frontend = Frontend::new(Language::Croatian);
    for &(text, syllables, second_stress) in cases {
        let utterance = read(&frontend, text);
        assert_eq!(utterance.syllable_count, syllables, "{text}");
        assert_eq!(stressed_syllables(&utterance), [0, second_stress], "{text}");
        require_one_word(&utterance, text);
        let vowels = nuclei(&utterance);
        assert_eq!(vowels[0].accent, F, "{text}");
        assert!(!vowels[0].is_long, "{text}");
        assert!(!vowels[1].stressed, "{text}");
    }
}

/// Tiflo components retain their independent syllables and prosody
#[test]
fn tiflo_components_retain_their_independent_syllables_and_prosody() {
    let frontend = Frontend::new(Language::Croatian);
    #[rustfmt::skip]
    let cases: &[(&str, &str)] = &[
        ("tiflonova", "nova"),
        ("tiflotehnika", "tehnika"),
        ("tiflotehnikama", "tehnikama"),
        ("tiflologija", "logija"),
        ("tiflopedagogija", "pedagogija"),
        ("tifloprst", "prst"),
    ];
    let prefix = nuclei(&read(&frontend, "tiflo"));
    assert_eq!(prefix.len(), 2);
    for &(compound_text, tail_text) in cases {
        let compound = nuclei(&read(&frontend, compound_text));
        let mut separate = prefix.clone();
        separate.extend(nuclei(&read(&frontend, tail_text)));
        assert_eq!(compound.len(), separate.len(), "{compound_text}");
        for (joined, apart) in compound.iter().zip(&separate) {
            assert_eq!(joined.ph, apart.ph, "{compound_text}");
            assert_eq!(joined.stressed, apart.stressed, "{compound_text}");
            assert_eq!(joined.accent, apart.accent, "{compound_text}");
            assert_eq!(joined.is_long, apart.is_long, "{compound_text}");
        }
    }
    let technical = nuclei(&read(&frontend, "tiflotehnika"));
    assert_eq!(technical[2].accent, R); // dictionary tèhnika
    assert!(!technical[2].is_long);
    // Splitting the first spelling must not merge its following real word.
    let phrase = read(&frontend, "TifloNova radi");
    assert_eq!(word_starts(&phrase), 2);
    assert_ne!(phrase.phones[0].word, last_word(&phrase));
}

/// Written tiflo accents override component stress
#[test]
fn written_tiflo_accents_override_component_stress() {
    let mut frontend = Frontend::new(Language::Croatian);
    let written = read(&frontend, "tiflónova");
    assert_eq!(stressed_syllables(&written), [1]);
    require_one_word(&written, "tiflónova");
    assert_eq!(nuclei(&written)[1].accent, R);
    assert!(nuclei(&written)[1].is_long);
    let written_tail = read(&frontend, "tiflonóva");
    assert_eq!(stressed_syllables(&written_tail), [2]);
    assert!(nuclei(&written_tail)[2].is_long);
    // Written accents retain priority even over a user entry for the word.
    frontend.set_user_lexicon(user(r#"{"entries":[{"word":"tiflon/o:va"}]}"#));
    assert_eq!(stressed_syllables(&read(&frontend, "tiflónova")), [1]);
}

/// User tiflo words stems and verbs override splitting
#[test]
fn user_tiflo_words_stems_and_verbs_override_splitting() {
    #[rustfmt::skip]
    let cases: &[(&str, &str, usize, bool)] = &[
        (r#"{"entries":[{"word":"tifl/o:nova"}]}"#, "TifloNova", 1, false),
        (r#"{"entries":[{"word":"tifl/o:nov*"}]}"#, "tiflonovom", 1, false),
        (r#"{"entries":[{"verb":"tiflon/ov=ia"}]}"#, "tiflonoviti", 2, true),
        (r#"{"entries":[{"verb":"tiflon/ov=ia"}]}"#, "TifloNoviti", 2, true),
    ];
    for &(json, text, stress, verb) in cases {
        let mut frontend = Frontend::new(Language::Croatian);
        let (lexicon, report) = UserLexicon::parse(json);
        assert_eq!(report.rejected, 0, "{json}");
        assert_eq!(if verb { report.verbs } else { report.words }, 1, "{json}");
        frontend.set_user_lexicon(Some(lexicon));
        let utterance = read(&frontend, text);
        assert_eq!(stressed_syllables(&utterance), [stress], "{text}");
        require_one_word(&utterance, text);
    }
    // A foreign-language override must not suppress the Croatian preference.
    let mut frontend = Frontend::new(Language::Croatian);
    frontend.set_user_lexicon(user(r#"{"entries":[{"word":"tifl/o:nova","language":"sr"}]}"#));
    assert_eq!(stressed_syllables(&read(&frontend, "tiflonova")), [0, 2]);
    frontend.set_user_lexicon(None);
    assert_eq!(stressed_syllables(&read(&frontend, "tiflonova")), [0, 2]);
}

/// The tiflo pronunciation preference holds in the three languages (I-199)
#[test]
fn the_tiflo_pronunciation_preference_holds_in_the_three_languages() {
    for language in THREE {
        let frontend = Frontend::new(language);
        let brand = read(&frontend, "tiflonova");
        assert_eq!(stressed_syllables(&brand), [0, 2], "{language:?}");
        require_one_word(&brand, "tiflonova");
        let prefix = read(&frontend, "tiflo");
        assert_eq!(stressed_syllables(&prefix), [0], "{language:?}");
        assert_eq!(prefix.syllable_count, 2);
        require_one_word(&prefix, "tiflo");
    }
}

/// DNA in capitals is spelled where the sentence shows the acid, and is the genitive of
/// dno elsewhere (the maintainer's answer of 2026-12-28; I-216).
#[test]
fn dna_is_the_acid_or_the_bottom_by_the_sentence() {
    let acid = [
        "Rezultati DNA testa.",
        "Molekula DNA je duga.",
        "DNA je molekula.",
        "Deoksiribonukleinska kiselina (DNA)",
        "Struktura DNA-a je poznata.",
        "Izoliran je iz DNA uzorka.",
        "Kada se DNA nalazi u stanici",
        "DNA i RNA",
        "DNA-TEST",
        "DNA TEST OČINSTVA",
        "ANALIZA DNA U ZAGREBU",
        "mtDNA",
        "cDNA",
    ];
    let bottom = [
        "Dno dna.",
        "Stigao sam do dna.",
        "Ispili smo čaše do dna.",
        "Stigao sam do DNA.",
        "DNO DNA",
        "RAVNO DO DNA",
        "STIGAO SAM DO DNA",
        "S MORSKOG DNA",
        "STRUKTURA DNA JEZERA",
        "S dvadeset pet METARA DNA MORA",
        "DNA",
        "Vrh Dna.",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let is_word = |text: &str| {
            let mut clauses = crate::text::clauses::split_clauses(&chars(text));
            frontend.mark_clauses(&mut clauses);
            let read: String =
                clauses.iter().map(|clause| phones_of(&frontend.process(&clause.text, clause.punct, false))).collect();
            read.contains("dn'a")
        };
        for text in acid {
            assert!(!is_word(text), "{language:?} {text}");
        }
        for text in bottom {
            assert!(is_word(text), "{language:?} {text}");
        }
    }
}

/// STA in capitals is the news agency, spelled (the maintainer's answer of
/// 2026-12-28), but in a text of capitals a word: šta without its diacritic, and the
/// Slovenian verb.
#[test]
fn sta_is_the_agency_or_the_word_by_the_sentence() {
    let agency = [
        "STA",
        "Izvor: STA.",
        "Izvor: FENA, STA, SRNA",
        "(STA)",
        "Pripravila Matjaž Polanič in STA",
        "Agencija STA i Hina",
        "Kot so za STA povedali v Lisci",
        "novinar STA-e",
    ];
    let word = ["STA RADIS", "KJE STA BILA", "TUKAJ STA dva KLJUČA", "KI STA JI SKUPAJ", "Kje sta bila?", "Sta doma?"];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let frontend = Frontend::new(language);
        let read = |text: &str| -> String {
            let mut clauses = crate::text::clauses::split_clauses(&chars(text));
            frontend.mark_clauses(&mut clauses);
            clauses.iter().map(|clause| phones_of(&frontend.process(&clause.text, clause.punct, false)) + " ").collect()
        };
        let spelled = |text: &str| {
            let letters: String =
                read(text).chars().filter(|c| c.is_alphabetic()).flat_map(char::to_lowercase).collect();
            letters.contains("estea") || letters.contains("estéa")
        };
        for text in agency {
            assert!(spelled(text), "{language:?} {text}: {}", read(text));
        }
        for text in word {
            assert!(!spelled(text), "{language:?} {text}: {}", read(text));
        }
    }
    // The question word in capitals without its diacritic (I-219; the maintainer's note of
    // 2026-12-28), and the agency beside it
    let question = [
        "STA RADIS?",
        "STA TO RADIS?",
        "STA IMA?",
        "STA CES DANAS RADITI?",
        "STA?",
        "A STA?",
        "Ma STA RADIS?",
        "Ma STA RADIS",
        "STA radis?",
        "STA radiš",
        "STA ima novo?",
        "STA IMA, Marko?",
        "Marko, STA ima novo?",
        "Ne znam STA da radim.",
        "Ne znam STA to znači.",
        "Reci STA ćeš sutra.",
        "NE ZNAM STA DA RADIM",
        "ШТА РАДИШ, А СТА ИМА?",
    ];
    let source = [
        "IZVOR: STA",
        "AGENCIJA STA JAVLJA",
        "STA, HINA I APA",
        "HINA I STA",
        "STA javlja o potresu.",
        "STA je objavila vijest.",
        "Je li STA objavila vijest?",
        "Prenose li to Hina i STA?",
        "Prenosi STA, a ne Hina.",
        "Vijest STA o izborima",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let marked = |text: &str| {
            let mut clauses = crate::text::clauses::split_clauses(&chars(text));
            frontend.mark_clauses(&mut clauses);
            clauses.iter().any(|clause| clause.text.contains(&crate::text::marks::LETTER_CODE_MARK))
        };
        for text in question {
            assert!(!marked(text), "{language:?} {text}");
        }
        for text in source {
            assert!(marked(text), "{language:?} {text}");
        }
    }
    let frontend = Frontend::new(Language::Serbian);
    let mut clauses = crate::text::clauses::split_clauses(&chars("Јавља СТА."));
    frontend.mark_clauses(&mut clauses);
    assert!(clauses[0].text.contains(&crate::text::marks::LETTER_CODE_MARK));
}

/// Croatian, Serbian and Bosnian have one set of accents (the maintainer, 26
/// December 2026, ISSUES.md I-199: "it's best for all words to be accentuated the
/// same for all 3 languages unless I specify a difference in the future"). Their
/// folders stay complete copies, and the files that decide an accent are the same
/// text. A difference the maintainer asks for goes into a file of the language
/// that is not here, or this list says why the file is left out.
#[test]
fn the_three_languages_have_one_set_of_accents() {
    macro_rules! copies {
        ($($file:literal),+ $(,)?) => {
            [$(($file, [
                include_str!(concat!("hr/", $file)),
                include_str!(concat!("sr/", $file)),
                include_str!(concat!("bs/", $file)),
            ])),+]
        };
    }
    let files = copies![
        "abbreviations.rs",
        "rulers.rs",
        "written_out.rs",
        "clause.rs",
        "stress.rs",
        "verbs.rs",
        "lexicon/mod.rs",
        "lexicon/entries.rs",
        "lexicon/verbs.rs",
        "tables/english.txt",
        "tables/jat.txt",
        "tables/persons.txt",
        "tables/places.txt",
        "tables/stress.txt",
    ];
    for (file, [hr, sr, bs]) in files {
        for (language, copy) in [("sr", sr), ("bs", bs)] {
            let line = hr.lines().zip(copy.lines()).position(|(a, b)| a != b).map(|at| at + 1);
            assert!(hr == copy, "languages/{language}/{file} is not hr/{file}; first other line: {line:?}");
        }
    }
}

/// An ekavian or ikavian word has the accent of its ijekavian spelling, in the
/// three languages (I-199)
#[test]
fn ekavian_and_ikavian_words_have_the_accent_of_the_ijekavian_ones() {
    #[rustfmt::skip]
    let words: &[(&str, &str)] = &[
        ("mlijeko", "mleko mliko"), ("mlijeka", "mleka mlika"), ("lijepa", "lepa lipa"), ("vrijeme", "vreme vrime"),
        ("vremena", "vremena"), ("dijete", "dete dite"), ("djeca", "deca dica"), ("uvijek", "uvek uvik"),
        ("vjera", "vera"), ("mjesto", "mesto misto"), ("bijela", "bela bila"), ("bijele", "bele"),
        ("rijeka", "reka"), ("riječ", "reč rič"), ("riječi", "reči"), ("svijet", "svet svit"),
        ("snijeg", "sneg snig"), ("predsjednik", "predsednik"), ("predsjednica", "predsednica"),
        ("primijetiti", "primetiti"), ("primijeti", "primeti"), ("promijeniti", "promeniti prominiti"),
        ("promijenio", "promenio"), ("podijeli", "podeli"), ("razumjeti", "razumeti razumiti"), ("vidjeti", "videti viditi"),
        ("željeti", "želeti željiti"), ("vidio", "video"), ("sjećam", "sećam"), ("sjećanje", "sećanje"),
        ("osjećaj", "osećaj osićaj"), ("osjećam", "osećam osićam"), ("ponedjeljak", "ponedeljak ponediljak"),
        ("nedjelja", "nedelja nedilja"), ("prijevoz", "prevoz"), ("prijelaz", "prelaz"), ("cijena", "cena cina"),
        ("cijeli", "celi cili"), ("lijevo", "levo livo"), ("ljepši", "lepši lipši"), ("vjernik", "vernik virnik"),
        ("vijest", "vest vist"), ("vijesti", "vesti visti"), ("savjet", "savet savit"), ("svjetlo", "svetlo svitlo"),
        ("bježati", "bežati bižati"), ("htjela", "htela htila"), ("smijeh", "smeh smih"), ("tijelo", "telo tilo"),
        ("obavijestiti", "obavestiti"), ("obavještava", "obaveštava"), ("rješenje", "rešenje rišenje"),
        ("zahtjev", "zahtev"), ("gdje", "gde gdi"), ("ovdje", "ovde ovdi"), ("cvijeće", "cveće cviće"),
        ("djevojka", "devojka divojka"), ("pjesma", "pesma pisma"), ("lijek", "lek lik"),
    ];
    // Spelled like another word, which it is read as: bila of biti, pisma of
    // pismo, lik the figure
    const OTHER_WORDS: &[&str] = &["bila", "pisma", "lik", "lipa", "željiti"];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(ijekavian, others) in words {
            let wanted = stress_of(&read(&frontend, ijekavian), 0);
            for other in others.split(' ').filter(|other| !OTHER_WORDS.contains(other)) {
                assert_eq!(stress_of(&read(&frontend, other), 0), wanted, "{language:?} {other}: {ijekavian}");
            }
        }
    }
    // The readings by the sentence see the ijekavian spelling too
    #[rustfmt::skip]
    let clauses: &[(&str, &str, u16)] = &[
        ("lepa vremena", "lijepa vremena", 1), ("Danas je Sveta Petka", "Danas je Sveta Petka", 3),
        ("posle nastupa", "poslije nastupa", 1), ("svetla boja", "svijetla boja", 1),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, ijekavian, word) in clauses {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, ijekavian), word),
                "{language:?} {text}"
            );
        }
    }
}

/// Collected Croatian words follow checked dictionary accents
#[test]
fn collected_croatian_words_follow_checked_dictionary_accents() {
    // Školski rječnik/HJP headwords and paradigms, not suffix predictions.
    // Source disagreements, homographs and the listener-preferred evènata
    // pronunciation are documented in docs/formant.md.
    #[rustfmt::skip]
    let cases: &[(&str, i32, usize, Accent, bool)] = &[
        ("slavlje", 2, 0, F, true), ("festivala", 4, 2, R, true),
        ("evenata", 4, 1, R, false), ("Evenata", 4, 1, R, false),
        ("razloga", 3, 0, R, true), ("zahvalnost", 3, 1, R, true),
        ("nasmiješeno", 4, 0, R, false), ("putovanja", 4, 2, R, true),
        ("krafna", 2, 0, R, true), ("glas", 1, 0, F, true),
        ("izvela", 3, 0, R, false), ("odvela", 3, 0, R, false),
        ("strpljenje", 3, 1, R, true), ("zavela", 3, 0, R, false),
        // pážnja long, the maintainer's accent queue of 2026-12-22, against
        // Školski rječnik's pàžnja
        ("dovela", 3, 0, R, false), ("pažnja", 2, 0, R, true),
        ("hrabrost", 2, 0, R, true), ("samopouzdanje", 6, 4, R, true),
        ("samodopadan", 5, 2, R, false), ("samodopadnost", 5, 2, R, false),
        ("nabava", 3, 0, R, false), ("konobar", 3, 0, R, false),
        ("namigne", 3, 0, R, false), ("ukraden", 3, 1, R, false),
        ("obijene", 4, 1, R, false), ("ubijene", 4, 1, R, false),
        ("razbijene", 4, 1, R, false),
        ("počinitelji", 5, 1, R, false), ("Špansko", 2, 0, R, true),
        ("špansko", 2, 0, R, true), ("društvo", 2, 0, R, true),
        ("rečeno", 3, 0, R, false), ("problema", 3, 1, R, true),
        ("travnjaku", 3, 0, F, true), ("terenu", 3, 1, R, true),
        ("trener", 2, 0, R, true), ("smisao", 3, 0, F, true),
        ("stanka", 2, 0, F, true), ("stvari", 2, 0, F, true),
        ("neću", 2, 0, R, true), ("prilika", 3, 0, R, true),
        ("komponenti", 4, 1, R, false), ("kolačić", 3, 1, R, false),
        ("kolačići", 4, 1, R, false), ("rep", 1, 0, F, true),
        ("krokodil", 3, 1, R, false), ("zec", 1, 0, F, true),
        ("vuk", 1, 0, F, true), ("žirafa", 3, 1, R, false),
        ("pantera", 3, 1, R, true),
        // Paradigm contrasts: do not extend one form's accent blindly.
        ("festival", 3, 1, R, false), ("festivalima", 5, 2, R, true),
        ("problem", 2, 0, R, false), ("problemi", 3, 1, R, true),
        ("teren", 2, 0, R, false), ("tereni", 3, 1, R, true),
        ("glasovi", 3, 0, F, false), ("repovi", 3, 0, F, false),
        ("zečevi", 3, 0, F, false), ("vukovi", 3, 0, F, false),
        ("razlozima", 4, 0, R, true), ("travnjacima", 4, 0, F, true),
        ("strpljenjem", 3, 1, R, true), ("zahvalnošću", 4, 1, R, true),
        ("samodopadnima", 6, 2, R, false), ("počiniteljima", 6, 1, R, false),
        ("namignuti", 4, 0, R, false), ("namignuo", 4, 0, R, false),
        ("namigni", 3, 0, R, false), ("namignemo", 4, 0, R, false),
        ("izveli", 3, 0, R, false), ("odveo", 3, 0, R, false),
        ("zavelo", 3, 0, R, false), ("dovele", 3, 0, R, false),
        ("izveden", 3, 1, R, false), ("odvede", 3, 1, R, false),
        ("zavedi", 3, 1, R, false), ("dovedena", 4, 1, R, false),
        ("ukradenima", 5, 1, R, false), ("obijenima", 5, 1, R, false),
        ("ubijenog", 4, 1, R, false), ("rečenima", 4, 0, R, false),
        ("razbijen", 3, 1, R, false), ("razbijeno", 4, 1, R, false),
        ("razbijenima", 5, 1, R, false),
        ("Španskoga", 3, 0, R, true), ("Španskom", 2, 0, R, true),
        ("stanci", 2, 0, F, true), ("prilici", 3, 0, R, true),
        ("smisla", 2, 0, F, true), ("smislovi", 3, 0, R, false),
        ("stvarima", 3, 0, R, true), ("nećeš", 2, 0, F, true),
        ("nećemo", 3, 0, F, true), ("komponenta", 4, 2, R, false),
        ("komponenata", 5, 1, R, false), ("kolačićima", 5, 1, R, false),
        ("krokodila", 4, 1, R, false), ("panterama", 4, 1, R, true),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, syllables, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(utterance.syllable_count, syllables, "{language:?} {text}");
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            require_one_word(&utterance, text);
        }
        let events = nuclei(&read(&frontend, "evenata"));
        assert!(language != Language::Croatian || events.iter().all(|vowel| !vowel.is_long));
    }
}

/// Collected nouns preserve dictionary tone length and inflection
#[test]
fn collected_nouns_preserve_dictionary_tone_length_and_inflection() {
    // Linguistic expectations from ŠR/HJP, including contrasts the generic
    // suffix rules cannot predict. Source disagreements: docs/formant.md.
    #[rustfmt::skip]
    let cases: &[(&str, i32, usize, Accent, bool)] = &[
        ("komarac", 3, 1, R, true), ("komarca", 3, 1, R, true),
        ("komarcima", 4, 1, R, true), ("komaraca", 4, 0, R, false),
        ("komarče", 3, 0, F, false),
        ("žalac", 2, 0, F, false), ("žalca", 2, 0, R, true),
        ("žalcima", 3, 0, R, true), ("žalaca", 3, 0, F, false),
        ("samac", 2, 0, R, true), ("samcem", 2, 0, R, true),
        ("samci", 2, 0, R, true), ("samaca", 3, 0, F, true),
        ("šarac", 2, 0, R, true), ("šarca", 2, 0, R, true),
        ("šarcima", 3, 0, R, true), ("šaraca", 3, 0, F, true),
        ("sokak", 2, 0, R, false), ("sokaka", 3, 1, R, true),
        ("sokaci", 3, 1, R, true), ("sokacima", 4, 1, R, true),
        ("planinarenje", 5, 2, R, true), ("planinarenjima", 6, 2, R, true),
        ("rimac", 2, 0, R, true), ("Rimac", 2, 0, R, true),
        ("rimca", 2, 0, R, true), ("Rimcem", 2, 0, R, true),
        ("Bare", 2, 0, R, true),
        ("općenito", 4, 1, R, false), ("općenitima", 5, 1, R, false),
        ("medijateka", 5, 3, R, true), ("medijateci", 5, 3, R, true),
        ("medijatekama", 6, 3, R, true),
        ("rotor", 2, 0, F, true), ("rotorima", 4, 0, F, true),
        ("aktivnost", 3, 1, R, true), ("aktivnošću", 4, 1, R, true),
        ("aktivnostima", 5, 1, R, true),
        ("element", 3, 0, R, false), ("elemenata", 5, 2, R, false),
        ("snimka", 2, 0, F, false), ("snimci", 2, 0, F, false),
        ("snimkama", 3, 0, F, false), ("snimaka", 3, 0, F, false),
        ("dodira", 3, 0, F, false), ("dodirima", 4, 0, F, false),
        ("naredba", 3, 0, R, true), ("naredaba", 4, 0, R, true),
        ("zvuk", 1, 0, F, true), ("zvuka", 2, 0, F, true),
        ("zvukovi", 3, 0, F, false), ("zvuci", 2, 0, F, true),
        ("glavni", 2, 0, R, false), ("glavnoga", 3, 0, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, syllables, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(utterance.syllable_count, syllables, "{language:?} {text}");
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            require_one_word(&utterance, text);
        }
        // Capitalization selects the name. Keep the ordinary lowercase and
        // all-capitals analyses separate, and do not capture related verbs.
        let name = nuclei(&read(&frontend, "Goran Bare"));
        assert!(name[2].stressed);
        assert_eq!(name[2].accent, R);
        assert!(name[2].is_long);
        assert!(!nuclei(&read(&frontend, "bare"))[0].is_long);
        assert!(!nuclei(&read(&frontend, "BARE"))[0].is_long);
        assert_eq!(stressed_syllables(&read(&frontend, "dodirati")), [1]);
        assert_eq!(stressed_syllables(&read(&frontend, "narediti")), [1]);
        // elementaran is ȅlementāran since the tester's list of 2026-12-11 (I-51)
        assert_eq!(stressed_syllables(&read(&frontend, "elementaran")), [0]);
    }
}

/// Case context selects Croatian accent homographs
#[test]
fn case_context_selects_croatian_accent_homographs() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("o vragu", 0, R, true), ("o crnom vragu", 0, R, true),
        ("k vragu", 0, F, true), ("tri vraga", 0, F, true),
        ("pet vraga", 0, R, true), ("pet crnih vraga", 0, R, true),
        ("u mraku", 0, R, true), ("po potpunom mraku", 0, R, true),
        ("prema mraku", 0, F, true), ("iz mraka", 0, F, true),
        ("na zraku", 0, R, true), ("na svježem jutarnjem zraku", 0, R, true),
        ("prema zraku", 0, F, true), ("bez zraka", 0, F, true),
        ("nema zraka", 0, F, true), ("svježim zrakom", 0, F, true),
        ("jedna zraka", 0, F, false), ("sunčeva zraka", 0, F, false),
        ("ovu zraku", 0, F, false), ("na lasersku zraku", 0, F, false),
        ("tom zrakom", 0, F, false), ("laserskom zrakom", 0, F, false),
        ("u toj zraci", 0, F, false), ("pet sunčevih zraka", 0, F, true),
        ("o vrȃgu", 0, F, true), ("pet vrȃga", 0, F, true),
        ("u mrȁku", 0, F, false), ("na zrȃku", 0, F, true),
        ("jedna zrȃka", 0, F, true),
        ("nova anketa", 1, R, false), ("dvije ankete", 1, R, false),
        ("pet anketa", 1, R, true), ("nekoliko anketa", 1, R, true),
        ("pet novih anketa", 1, R, true), ("pet ankèta", 1, R, false),
        ("nova vještina", 1, R, false), ("dvije vještine", 1, R, false),
        ("pet vještina", 1, R, true), ("nekoliko vještina", 1, R, true),
        ("mnogo novih vještina", 1, R, true), ("pet vještìna", 1, R, false),
        ("o glasu", 0, R, true), ("na dobrom glasu", 0, R, true),
        ("prema glasu", 0, F, true), ("po repu", 0, R, true),
        ("prema repu", 0, F, true), ("pet stvari", 0, R, true),
        ("mnogo stvari", 0, R, true), ("dvije stvari", 0, F, true),
        ("bez stvari", 0, F, true), ("o važnoj stvari", 0, R, true),
        ("gledam na stvari", 0, F, true), ("o komponenti", 2, R, false),
        ("prema novoj komponenti", 2, R, false), ("pet komponenti", 1, R, false),
        ("mnogo novih komponenti", 1, R, false),
        ("pet žirafa", 1, R, true), ("nekoliko pažnja", 0, R, true),
        ("nekoliko nabava", 0, F, false), ("pet društva", 0, R, true),
        ("pet vuka", 0, R, true), ("pet komponenta", 1, R, false),
        ("o zvuku", 0, R, true), ("o novom zvuku", 0, R, true),
        ("prema zvuku", 0, F, true), ("pet zvuka", 0, R, true),
        ("dvije snimke", 0, F, false), ("pet snimka", 0, F, true),
        // Explicit accents win over case cues.
        ("o glȃsu", 0, F, true), ("pet stvȃri", 0, F, true),
        ("o kompònenti", 1, R, false), ("pet žiràfa", 1, R, false),
        ("o zvȗku", 0, F, true), ("pet snȉmka", 0, F, false),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            let vowels = word_nuclei(&utterance, last_word(&utterance));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"gl^a:su"},{"word":"komp/onenti"},{"word":"žir/afa"},{"word":"ank/eta"},{"word":"vješt/ina"},{"word":"vr^agu"},{"word":"zr^a:ka"},{"word":"zr^a:ku"}]}"#));
        assert_eq!(nuclei(&read(&frontend, "o vragu"))[1].accent, F);
        assert!(!nuclei(&read(&frontend, "o vragu"))[1].is_long);
        assert!(nuclei(&read(&frontend, "jedna zraka"))[2].is_long);
        assert_eq!(nuclei(&read(&frontend, "na zraku"))[1].accent, F);
        assert!(!nuclei(&read(&frontend, "pet anketa"))[2].is_long);
        assert!(!nuclei(&read(&frontend, "pet vještina"))[2].is_long);
        let voice = nuclei(&read(&frontend, "o glasu"));
        assert_eq!(voice[1].accent, F);
        let component = nuclei(&read(&frontend, "o komponenti"));
        assert!(component[2].stressed);
        let giraffes = nuclei(&read(&frontend, "pet žirafa"));
        assert!(!giraffes[2].is_long);
    }
}

/// Croatian siguran and direktno keep their selected adjective accents
#[test]
fn croatian_siguran_and_direktno_keep_their_selected_adjective_accents() {
    // ŠR/HJP: sȉgūran and its positive forms, but sigùrnijī and sigúrnōst.
    // Croatian's lexicon omits post-accent length; stressed length is
    // checked independently so a broad sigur- stem cannot hide the contrast.
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("siguran", 0, F, false), ("Siguran", 0, F, false),
        ("SIGURAN", 0, F, false), ("sigurna", 0, F, false),
        ("sigurno", 0, F, false), ("sigurni", 0, F, false),
        ("sigurne", 0, F, false), ("sigurnu", 0, F, false),
        ("sigurnog", 0, F, false), ("sigurnoga", 0, F, false),
        ("sigurnome", 0, F, false), ("sigurnomu", 0, F, false),
        ("sigurnoj", 0, F, false), ("sigurnih", 0, F, false),
        ("sigurnim", 0, F, false), ("sigurnima", 0, F, false),
        ("sigurniji", 1, R, false), ("sigurnije", 1, R, false),
        ("sigurnijima", 1, R, false),
        ("sigurnost", 1, R, true), ("sigurnošću", 1, R, true),
        ("sigurnostima", 1, R, true),
        // User's HJP-listed dirèktno variant, including positive adjective
        // forms; the comparative already has the same short rising e.
        ("direktno", 1, R, false), ("Direktno", 1, R, false),
        ("DIREKTNO", 1, R, false), ("direktan", 1, R, false),
        ("direktna", 1, R, false), ("direktni", 1, R, false),
        ("direktne", 1, R, false), ("direktnu", 1, R, false),
        ("direktnog", 1, R, false), ("direktnoga", 1, R, false),
        ("direktnom", 1, R, false), ("direktnome", 1, R, false),
        ("direktnomu", 1, R, false), ("direktnoj", 1, R, false),
        ("direktnih", 1, R, false), ("direktnim", 1, R, false),
        ("direktnima", 1, R, false), ("direktniji", 1, R, false),
        ("direktnije", 1, R, false),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowel = nuclei(&utterance)[stress];
            assert_eq!(vowel.accent, tone, "{language:?} {text}");
            assert_eq!(vowel.is_long, long_vowel, "{language:?} {text}");
        }
        assert_eq!(nuclei(&read(&frontend, "síguran"))[0].accent, R);
        assert!(nuclei(&read(&frontend, "síguran"))[0].is_long);
        assert_eq!(stressed_syllables(&read(&frontend, "dìrektno")), [0]);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"sig/u:ran"}]}"#));
        let custom = nuclei(&read(&frontend, "siguran"));
        assert!(custom[1].stressed);
        assert_eq!(custom[1].accent, R);
        assert!(custom[1].is_long);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"d/irektno"}]}"#));
        assert_eq!(stressed_syllables(&read(&frontend, "direktno")), [0]);
    }
}

/// Collected household words retain dictionary accents across forms
#[test]
fn collected_household_words_retain_dictionary_accents_across_forms() {
    // Školski rječnik principal forms, with HJP for bȃjan/bȃjno.
    // See docs/formant.md for source disagreements and ambiguous spellings.
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("kontejnera", 1, R, false), ("kontejner", 1, R, false),
        ("kontejneru", 1, R, false), ("kontejnerom", 1, R, false),
        ("kontejneri", 1, R, false), ("kontejnere", 1, R, false),
        ("kontejnerima", 1, R, false),
        ("komoda", 1, R, false), ("komode", 1, R, false),
        ("komodi", 1, R, false), ("komodu", 1, R, false),
        ("komodom", 1, R, false), ("komodama", 1, R, false),
        ("stan", 0, F, true), ("stana", 0, F, true),
        ("stanu", 0, F, true), ("stanom", 0, F, true),
        ("stanovi", 0, F, false), ("stanova", 0, F, false),
        ("stanove", 0, F, false), ("stanovima", 0, F, false),
        ("ispuste", 0, R, false), ("ispust", 0, R, false),
        ("ispusta", 0, R, false), ("ispustom", 0, R, false),
        ("ispustima", 0, R, false), ("ispustim", 0, R, false),
        ("ispustiš", 0, R, false), ("ispustimo", 0, R, false),
        ("ispustiti", 1, R, false), ("ispustio", 1, R, false),
        ("ispustila", 1, R, false), ("ispusti", 1, R, false),
        ("ispušten", 0, R, false), ("ispuštena", 0, R, false),
        ("sastav", 0, R, true), ("sastava", 0, R, true),
        ("sastavu", 0, R, true), ("sastavom", 0, R, true),
        ("sastave", 0, R, true), ("sastavima", 0, R, true),
        ("rastava", 0, R, false), ("rastave", 0, R, false),
        ("rastavi", 0, R, false), ("rastavom", 0, R, false),
        ("rastavama", 0, R, false),
        ("tajna", 0, F, true), ("tajnama", 0, F, true),
        ("tajnoga", 0, F, true), ("tajnomu", 0, F, true),
        ("sjajna", 0, R, true), ("sjajan", 0, R, true),
        ("sjajno", 0, R, true), ("sjajni", 0, F, true),
        ("sjajnoga", 0, F, true), ("sjajnome", 0, F, true),
        ("sjajniji", 0, R, false), ("sjajnijima", 0, R, false),
        ("bajna", 0, F, true), ("bajan", 0, F, true),
        ("bajno", 0, F, true), ("bajnoga", 0, F, true),
        ("bajnima", 0, F, true),
        ("trajna", 0, R, true), ("trajan", 0, F, true),
        ("trajno", 0, F, true), ("trajni", 0, F, true),
        ("trajnoga", 0, F, true), ("trajnome", 0, F, true),
        ("trajniji", 0, R, false), ("trajnijima", 0, R, false),
        ("jajna", 0, F, true), ("jajni", 0, F, true),
        ("jajnoga", 0, F, true), ("jajnima", 0, F, true),
        ("jaje", 0, R, true), ("jaja", 0, R, true),
        ("jaju", 0, R, true), ("jajem", 0, R, true),
        ("jajima", 0, R, true), ("jajeta", 0, R, false),
        ("jajetu", 0, R, false), ("jajetom", 0, R, false),
        ("Kontejnera", 1, R, false), ("KOMODA", 1, R, false),
        ("Sastav", 0, R, true), ("TRAJNA", 0, R, true),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowel = nuclei(&utterance)[stress];
            assert_eq!(vowel.accent, tone, "{language:?} {text}");
            assert_eq!(vowel.is_long, long_vowel, "{language:?} {text}");
            require_one_word(&utterance, text);
        }
    }
}

/// Household noun and adjective homographs keep context and overrides
#[test]
fn household_noun_and_adjective_homographs_keep_context_and_overrides() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("u stanu", 0, R, true), ("u novom stanu", 0, R, true),
        ("prema stanu", 0, F, true),
        ("pet komoda", 1, R, true), ("mnogo komoda", 1, R, true),
        ("nova komoda", 1, R, false), ("pet rastava", 0, F, false),
        ("jedna rastava", 0, R, false), ("glazbeni sastavi", 0, R, true),
        ("Sastavi", 0, R, false), ("sastaviti", 0, R, false),
        ("sastavio", 0, R, false),
        ("oni ispuste", 0, R, false), ("kroz ispuste", 0, R, false),
        ("u stȃnu", 0, F, true), ("pet komòda", 1, R, false),
        ("pet ràstava", 0, R, false),
        ("sjȃjna", 0, F, true), ("trȃjna", 0, F, true),
        ("komóda", 1, R, true), ("rȃstava", 0, F, true),
    ];
    for language in THREE {
        let mut frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            let vowels = word_nuclei(&utterance, last_word(&utterance));
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // The noun's rare vocative stȃne must not lengthen the verb stȁne.
        assert!(!nuclei(&read(&frontend, "stane"))[0].is_long);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"st^a:nu"},{"word":"kom/oda"},{"word":"r/a:stava"}]}"#));
        assert_eq!(nuclei(&read(&frontend, "u stanu"))[1].accent, F);
        assert!(!nuclei(&read(&frontend, "pet komoda"))[2].is_long);
        assert!(nuclei(&read(&frontend, "pet rastava"))[1].is_long);
    }
}

/// Presvlacenje keeps the root accent across noun cases
#[test]
fn presvlacenje_keeps_the_root_accent_across_noun_cases() {
    // ŠR presvláčēnje, G presvláčēnja: long rising a, not generic -énje.
    // Croatian output omits post-accent length, so the following e stays short.
    for language in THREE {
        let frontend = Frontend::new(language);
        let forms: &[&str] = &[
            "presvlačenje",
            "presvlačenja",
            "presvlačenju",
            "presvlačenjem",
            "presvlačenjima",
            "Presvlačenje",
            "PRESVLAČENJE",
        ];
        for &text in forms {
            let utterance = read(&frontend, text);
            assert_eq!(stressed_syllables(&utterance), [1], "{language:?} {text}");
            let vowels = nuclei(&utterance);
            assert_eq!(vowels[1].accent, R, "{language:?} {text}");
            assert!(vowels[1].is_long, "{language:?} {text}");
            assert!(!vowels[2].is_long, "{language:?} {text}");
        }
    }
}

/// Croatian ivac nouns keep their dictionary paradigms
#[test]
fn croatian_ivac_nouns_keep_their_dictionary_paradigms() {
    // ŠR where available, HJP otherwise. The genitive plural is not
    // uniformly stressed like the lemma; -ljivac/-njivac are separate.
    // The stem, its stress and length, and those of the genitive plural
    // with its tone.
    #[rustfmt::skip]
    let families: &[(&str, usize, bool, usize, Accent, bool)] = &[
        ("pozitiv", 2, true, 1, R, false),
        ("negativ", 2, true, 1, R, false),
        ("depresiv", 2, true, 1, R, false),
        ("emotiv", 2, true, 1, R, false),
        ("agresiv", 2, true, 1, R, false),
        ("kreativ", 2, true, 1, R, false),
        ("primitiv", 2, true, 1, R, false),
        ("operativ", 3, true, 2, R, false),
        ("konzervativ", 3, true, 2, R, false),
        ("rekreativ", 3, true, 2, R, false),
        ("naiv", 1, true, 0, R, false),
        ("kriv", 0, true, 0, F, true),
        ("siv", 0, true, 0, F, true),
        ("živ", 0, true, 0, F, true),
        ("sumnjiv", 0, false, 0, R, false),
        ("plašljiv", 0, false, 0, R, false),
        ("šutljiv", 0, false, 0, R, false),
        ("stidljiv", 0, false, 0, R, false),
        ("sramežljiv", 1, false, 1, R, false),
        ("zavidljiv", 1, false, 1, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(stem, stress, long_vowel, plural_stress, plural_tone, plural_long) in families {
            for ending in ["ac", "ca", "cu", "cem", "ci", "ce", "cima", "aca"] {
                let text = format!("{stem}{ending}");
                let genitive_plural = ending == "aca";
                let stress = if genitive_plural { plural_stress } else { stress };
                let utterance = read(&frontend, &text);
                assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
                let vowel = nuclei(&utterance)[stress];
                assert_eq!(vowel.accent, if genitive_plural { plural_tone } else { R }, "{language:?} {text}");
                assert_eq!(
                    vowel.is_long,
                    if genitive_plural { plural_long } else { long_vowel },
                    "{language:?} {text}"
                );
                require_one_word(&utterance, &text);
            }
        }
        // Only vocatives explicitly accented by ŠR/HJP are prescribed here.
        #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("pozitivče", 2, R, true), ("depresivče", 0, F, false),
        ("kreativče", 1, R, false), ("primitivče", 0, F, false),
        ("konzervativče", 0, F, false), ("naivče", 0, F, false),
        ("krivče", 0, F, true), ("sivče", 0, R, true),
        ("sumnjivče", 0, R, false), ("plašljivče", 0, R, false),
        ("šutljivče", 0, R, false), ("stidljivče", 0, R, false),
        ("sramežljivče", 1, R, false),
        ("Pozitivac", 2, R, true), ("NEGATIVAC", 2, R, true),
        ("Depresivaca", 1, R, false), ("EMOTIVACA", 1, R, false),
    ];
        for &(text, stress, tone, long_vowel) in cases {
            let utterance = read(&frontend, text);
            assert_eq!(stressed_syllables(&utterance), [stress], "{language:?} {text}");
            let vowel = nuclei(&utterance)[stress];
            assert_eq!(vowel.accent, tone, "{language:?} {text}");
            assert_eq!(vowel.is_long, long_vowel, "{language:?} {text}");
        }
    }
}

/// Ivac noun accents respect written and user overrides
#[test]
fn ivac_noun_accents_respect_written_and_user_overrides() {
    for language in THREE {
        let mut frontend = Frontend::new(language);
        let mut vowels = nuclei(&read(&frontend, "pȍzitivac"));
        assert!(vowels[0].stressed);
        assert_eq!(vowels[0].accent, F);
        assert!(!vowels[0].is_long);
        vowels = nuclei(&read(&frontend, "žìvac"));
        assert_eq!(vowels[0].accent, R);
        assert!(!vowels[0].is_long);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"poz/itivac"},{"word":"emot/i:vaca"}]}"#));
        assert_eq!(stressed_syllables(&read(&frontend, "pozitivac")), [1]);
        vowels = nuclei(&read(&frontend, "emotivaca"));
        assert!(vowels[2].stressed);
        assert_eq!(vowels[2].accent, R);
        assert!(vowels[2].is_long);
    }
}

/// Biti participles keep hiatus without breaking the jat reflex
#[test]
fn biti_participles_keep_hiatus_without_breaking_the_jat_reflex() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for text in ["obijene", "ubijene", "razbijene", "dobijene", "neubijene"] {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(vowels.len(), if text == "neubijene" { 5 } else { 4 }, "{text}");
        }
        for text in ["bijel", "bijedan", "pobijeljen", "obaviješten"] {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels.iter().any(|vowel| vowel.is_long), "{text}");
        }
    }
    let frontend = Frontend::new(Language::Croatian);
    let vowels = nuclei(&read(&frontend, "obijene"));
    assert_eq!(vowels[1].ph, Ph::I);
    assert_eq!(vowels[2].ph, Ph::E);
    assert!(!vowels[1].is_long);
    assert!(!vowels[2].is_long);
}

/// The "ije" that is not jat is two syllables: the surnames in -ijević, the
/// adjectives and names in -ijev, the participles of piti, and the loans. Every
/// one was one syllable, "Dimitrjević" (ISSUES.md I-123). The jat words that
/// look like them stay as they were.
#[test]
fn ije_is_two_syllables_where_it_is_not_jat() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let count = |text: &str| nuclei(&read(&frontend, text)).len();
        for (text, syllables) in [
            ("Dimitrijević", 5),
            ("Matijevića", 5),
            ("Прокопијевић", 5),
            ("Kijev", 2),
            ("kijevski", 3),
            ("litijeva", 4),
            ("Natrijev", 3),
            ("kalcijeva", 4),
            ("radijevac", 4),
            ("Grigorijev", 4),
            ("popijena", 4),
            ("ispijen", 3),
            ("nerazvijena", 5),
            ("Marijeta", 4),
            ("Vijetnam", 3),
            ("pijetet", 3),
            ("varijetet", 4),
            ("dijeceza", 4),
            ("audijencija", 6),
            ("karijes", 3),
            ("klijenata", 4),
            ("čijeg", 2),
            // Words formed from dijeta (I-141), and others whose ije was one
            ("dijeta", 3),
            ("dijetalna", 4),
            ("dijetni", 3),
            ("dijetetičar", 5),
            ("dijetetski", 4),
            ("dijelektrik", 4),
            ("radijestezija", 6),
            ("alijenacija", 6),
            ("nehigijenski", 5),
            ("suzbijen", 3),
            ("zbijena", 3),
        ] {
            assert_eq!(count(text), syllables, "{language:?} {text}");
        }
        for (text, syllables) in [
            ("cijev", 1),
            ("dvocijevni", 3),
            ("crijevo", 2),
            ("lijevo", 2),
            ("ulijevo", 3),
            ("kolijevka", 3),
            ("popijevka", 3),
            ("ogrijev", 2),
            ("prijevod", 2),
            ("donijevši", 3),
            ("nasmijevati", 4),
            ("razumijevanje", 5),
            ("zahtijeva", 3),
            ("uspijeva", 3),
            ("snabdijevati", 4),
            ("dogorijeva", 4),
            ("sijevati", 3),
            ("korijenski", 3),
            ("vijenci", 2),
            ("razgovijetan", 4),
            ("donijeta", 3),
            ("snijeg", 1),
            ("dijete", 2),
            ("bijelo", 2),
            ("bijedan", 2),
            ("dijela", 2),
        ] {
            assert_eq!(count(text), syllables, "{language:?} {text}");
        }
    }
}

/// nijedan is ni + jedan, three syllables, not the long ije of jat that had
/// made it "njédan" (ISSUES.md I-44), in every form and language; nìjedan in
/// the three languages (the tester and the maintainer, I-44 and I-199);
/// Croatian nijedanput on dan (the tester, 2026-12-11, I-51; HJP nijedànpūt)
#[test]
fn nijedan_is_three_syllables_in_every_form() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for text in [
            "nijedan",
            "nijedna",
            "nijedno",
            "nijednu",
            "nijednog",
            "nijednoj",
            "nijednim",
            "nijedanput",
            "Nijedan",
            "Nijednu stvar",
        ] {
            let vowels = nuclei(&read(&frontend, text));
            let count = if matches!(text, "nijedanput" | "Nijednu stvar") { 4 } else { 3 };
            let stress = if text == "nijedanput" { 2 } else { 0 };
            assert_eq!(vowels.len(), count, "{language:?} {text}");
            assert_eq!(vowels[0].ph, Ph::I, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, R, "{language:?} {text}");
            assert!(!vowels[stress].is_long, "{language:?} {text}");
        }
        // Other words with ije read as before
        for (text, count) in [("nije", 2), ("snijeg", 1), ("namijenjen", 3)] {
            assert_eq!(nuclei(&read(&frontend, text)).len(), count, "{language:?} {text}");
        }
    }
}

/// Testament to nogomet families follow the checked Croatian paradigms
#[test]
fn testament_to_nogomet_families_follow_the_checked_croatian_paradigms() {
    // Školski rječnik principal forms; HJP for pediker/pedikerski and
    // nogometaški. ŠR is preferred for bògatstvo and medìcīnskī.
    // The Croatian voice omits unstressed lengths, including G plural.
    #[rustfmt::skip]
    let families: &[(&[&str], usize, Accent, bool)] = &[
        (&["testament", "testamenta", "testamentu", "testamentom",
          "testamenti", "testamente", "testamentima", "testamenata"], 1, R, false),
        (&["bogatstvo", "bogatstva", "bogatstvu", "bogatstvom",
          "bogatstvima", "bogatstava"], 0, R, false),
        (&["sažetak", "sažetka", "sažetku", "sažetkom", "sažetke",
          "sažeci", "sažecima", "sažetci", "sažetcima"], 1, R, true),
        (&["sažetaka"], 0, R, false),
        (&["salon"], 0, R, false),
        (&["salona", "salonu", "salonom", "saloni", "salone", "salonima"], 1, R, true),
        (&["salonski", "salonska", "salonskoj", "salonskima"], 0, R, false),
        (&["pediker"], 1, R, false),
        (&["pedikera", "pedikeru", "pedikerom", "pedikeri", "pedikere", "pedikerima"], 2, R, true),
        (&["pedikerski", "pedikerska", "pedikersko", "pedikerske",
          "pedikersku", "pedikerskog", "pedikerskoga", "pedikerskom",
          "pedikerskome", "pedikerskomu", "pedikerskoj", "pedikerskih",
          "pedikerskim", "pedikerskima"], 1, R, false),
        (&["poklanjati", "poklanjam", "poklanjaš", "poklanja", "poklanjamo",
          "poklanjate", "poklanjaju", "poklanjaj", "poklanjajte",
          "poklanjao", "poklanjala", "poklanjali", "poklanjan",
          "poklanjana", "poklanjanje", "poklanjanja", "poklanjajući"], 0, R, false),
        (&["obzir", "obzira", "obziru", "obzirom", "obziri", "obzire", "obzirima"], 0, F, false),
        (&["medicinski", "medicinska", "medicinsko", "medicinske", "medicinsku",
          "medicinskog", "medicinskoga", "medicinskom", "medicinskome",
          "medicinskomu", "medicinskoj", "medicinskih", "medicinskim", "medicinskima"], 1, R, false),
        // The adjective must not change the noun medicína.
        (&["medicina", "medicine", "medicinu", "medicinom"], 2, R, true),
        (&["nogomet", "nogometa", "nogometu", "nogometom", "nogomete",
          "nogometi", "nogometima", "Nogomet", "NOGOMET"], 0, F, false),
        (&["nogometni", "nogometna", "nogometno", "nogometne", "nogometnu",
          "nogometnog", "nogometnoga", "nogometnom", "nogometnome",
          "nogometnomu", "nogometnoj", "nogometnih", "nogometnim", "nogometnima"], 0, F, false),
        // Related player nouns and their adjective have different accents.
        (&["nogometaš"], 2, R, false),
        (&["nogometaša", "nogometašu", "nogometašem", "nogometaši",
          "nogometaše", "nogometašima"], 3, R, true),
        (&["nogometaški", "nogometaška", "nogometaškoj", "nogometaškima"], 2, R, false),
        (&["nogometašica", "nogometašice", "nogometašici", "nogometašicu",
          "nogometašicom", "nogometašicama"], 3, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(words, stress, tone, long_vowel) in families {
            for &text in words {
                let vowels = nuclei(&read(&frontend, text));
                assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
                assert!(vowels[stress].stressed, "{language:?} {text}");
                assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
                assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
                for vowel in &vowels {
                    assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
                }
            }
        }
    }
}

/// Testament to nogomet accents survive context and allow overrides
#[test]
fn testament_to_nogomet_accents_survive_context_and_allow_overrides() {
    for language in THREE {
        let mut frontend = Frontend::new(language);
        // In ordinary phrases, compare each target's nuclei with its isolated form.
        #[rustfmt::skip]
    let cases: &[(&str, &str, u16)] = &[
        ("s obzirom na", "obzirom", 1),
        ("ja poklanjam knjigu", "poklanjam", 1),
        ("medicinska sestra", "medicinska", 0),
        ("nogometna lopta", "nogometna", 0),
        ("iz salona", "salona", 1),
        ("nekoliko sažetaka", "sažetaka", 1),
    ];
        for &(phrase, word, index) in cases {
            let in_phrase = word_nuclei(&read(&frontend, phrase), index);
            let alone = nuclei(&read(&frontend, word));
            assert_eq!(in_phrase.len(), alone.len(), "{language:?} {phrase}");
            for (inside, single) in in_phrase.iter().zip(&alone) {
                assert_eq!(inside.stressed, single.stressed, "{language:?} {phrase}");
                assert_eq!(inside.accent, single.accent, "{language:?} {phrase}");
                assert_eq!(inside.is_long, single.is_long, "{language:?} {phrase}");
            }
        }
        // HJP's alternatives and the vocatives can still be requested explicitly.
        assert!(nuclei(&read(&frontend, "bogàtstvo"))[1].stressed);
        assert_eq!(nuclei(&read(&frontend, "mȅdicinska"))[0].accent, F);
        assert_eq!(nuclei(&read(&frontend, "pȅdikeru"))[0].accent, F);
        assert_eq!(nuclei(&read(&frontend, "nȍgometašu"))[0].accent, F);
        frontend.set_user_lexicon(user(
            r#"{"entries":[{"word":"bog/atstvo"},{"word":"m^edicinska"},{"verb":"pokl/a:nj=a"}]}"#,
        ));
        assert!(nuclei(&read(&frontend, "bogatstvo"))[1].stressed);
        assert_eq!(nuclei(&read(&frontend, "medicinska"))[0].accent, F);
        assert!(nuclei(&read(&frontend, "poklanjam"))[1].is_long);
        assert!(nuclei(&read(&frontend, "pòklanjam"))[0].stressed);
    }
}

/// Collected Croatian accents preserve stress tone and vowel quantity
#[test]
fn collected_croatian_accents_preserve_stress_tone_and_vowel_quantity() {
    // Independently checked against Školski rječnik/HJP principal forms.
    // mnom is the user's short-vowel preference; godišnjakinja is the
    // bare age component, by analogy with attested petogodišnjakinja.
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("stanovnik", 1, R, false), ("stanovnika", 2, R, true),
        ("stanovniku", 2, R, true), ("stanovnici", 2, R, true),
        ("stanovnicima", 2, R, true), ("stanovniče", 0, F, false),
        ("stanovnica", 1, R, false), ("stanovnicama", 1, R, false),
        ("stanovništvo", 2, R, true),
        ("stanar", 0, R, false), ("stanara", 1, R, true),
        ("stanaru", 1, R, true), ("stanare", 1, R, true),
        ("stanarima", 1, R, true),
        ("pretpostave", 1, R, false), ("pretpostaviti", 1, R, false),
        ("pretpostavim", 1, R, false), ("pretpostavio", 1, R, false),
        ("pretpostavljena", 1, R, false),
        ("tu", 0, F, true), ("često", 0, F, true), ("češće", 0, F, false),
        ("magazin", 0, F, false), ("magazini", 0, F, false),
        ("magazinima", 0, F, false), ("Magazin", 0, F, false),
        ("nebesa", 1, R, false), ("nebesima", 1, R, false),
        ("događaju", 1, R, true), ("događati", 1, R, true),
        ("događao", 1, R, true), ("događa", 0, R, false),
        ("događaj", 0, F, false), ("događaji", 0, F, false),
        ("pad", 0, F, true), ("padu", 0, F, true),
        ("padovi", 0, F, false), ("padovima", 0, F, false),
        ("pada", 0, F, false), ("padala", 0, F, false),
        ("osjećam", 0, R, false), ("osjećaju", 0, R, false),
        ("osjećala", 0, R, false), ("osjećaj", 0, F, false),
        ("ostavio", 0, R, false), ("ostaviti", 0, R, false),
        ("ostavila", 0, R, false), ("ostavljen", 0, R, false),
        ("mnom", 0, F, false),
        ("radnik", 0, F, true), ("radnika", 0, F, true),
        ("radnici", 0, F, true), ("radnicima", 0, F, true),
        ("radniče", 0, F, true), ("radnica", 0, F, true),
        ("radnicama", 0, F, true),
        // a Croatian tester and the maintainer (ISSUES.md I-58)
        ("dokument", 2, R, false), ("dokumenti", 2, R, false),
        ("dokumentima", 2, R, false), ("dokumenata", 2, R, false),
        ("dokumentarac", 3, R, true),
        ("pokušala", 0, R, false), ("pokušati", 0, R, false),
        ("pokušao", 0, R, false), ("pokušaju", 0, R, false),
        ("zavod", 0, R, true), ("zavodima", 0, R, true),
        ("imovina", 1, R, false), ("imovinom", 1, R, false),
        ("imovinama", 1, R, false),
        ("susretao", 0, R, false), ("susretati", 0, R, false),
        ("susretala", 0, R, false), ("susrećem", 0, R, false),
        ("mirovina", 1, R, false), ("mirovini", 1, R, false),
        ("mirovinama", 1, R, false),
        ("ministarstvo", 2, R, true), ("ministarstva", 2, R, true),
        ("ministarstvima", 2, R, true), ("ministarstava", 1, R, false),
        ("navod", 0, R, true), ("navoda", 0, R, true),
        ("navodima", 0, R, true),
        ("godišnjak", 0, R, false), ("godišnjaka", 0, R, false),
        ("godišnjacima", 0, R, false), ("godišnjakinja", 2, R, false),
        ("godišnjakinjama", 2, R, false),
        ("petogodišnjak", 2, R, false), ("petogodišnjakinja", 4, R, false),
        ("dvadesetogodišnjakinjama", 6, R, false),
        ("stablo", 0, R, true), ("stabla", 0, R, true),
        ("stablu", 0, R, true), ("stablom", 0, R, true),
        ("stablima", 0, R, true), ("stabala", 1, R, true),
        ("zelenilo", 1, R, false), ("zelenila", 1, R, false),
        ("zelenilu", 1, R, false), ("zelenilom", 1, R, false),
        ("zelenilima", 1, R, false),
        ("tobogan", 0, F, false), ("tobogana", 0, F, false),
        ("toboganu", 0, F, false), ("toboganom", 0, F, false),
        ("tobogani", 0, F, false), ("tobogane", 0, F, false),
        ("toboganima", 0, F, false), ("Tobogan", 0, F, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            for vowel in &vowels {
                assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
            }
        }
    }
}

/// A Croatian tester's list of 2026-11-26: where the stress goes and where
/// the stressed vowel is long, with HJP's accent type and case forms. Four
/// follow the tester against HJP, one syllable after its rising accent
/// (instrumént, pauzíra, pozícija, umétanje). Serbian and Bosnian since I-88.
#[test]
fn a_croatian_testers_accents_of_2026_11_26() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        // The stress on another syllable
        ("namještaj", 0, F, false), ("namještaja", 0, F, false),
        ("precizno", 0, F, false), ("precizan", 0, F, false),
        ("preciznost", 0, F, false),
        ("pomicanje", 0, R, false), ("pomicati", 0, R, false),
        ("pomičem", 0, R, false),
        ("control", 0, F, false), ("Control", 0, F, false),
        ("neprekinuti", 1, R, false), ("neprekinut", 1, R, false),
        ("prekinuti", 0, R, false),
        ("duljina", 1, R, false), ("duljine", 1, R, false),
        ("oktava", 1, R, true), ("oktave", 1, R, true),
        ("napraviti", 0, R, false), ("napravim", 0, R, false),
        ("napravio", 0, R, false), ("napravljen", 0, R, false),
        ("metoda", 1, R, true), ("metode", 1, R, true),
        ("instrument", 1, R, false), ("instrumenta", 1, R, false),
        ("korištenjem", 1, R, true), ("korištenje", 1, R, true),
        ("pauzira", 1, R, false), ("pauzirati", 2, R, true),
        ("nastalu", 0, R, false), ("nastala", 0, R, false),
        ("nastao", 0, R, false),
        ("ostavljanja", 1, R, true), ("ostavljati", 0, R, false),
        ("praznina", 1, R, false),
        ("pokriveni", 0, R, false), ("pokriven", 0, R, false),
        // The stress where it was, now long
        ("zarez", 0, R, true), ("zareza", 0, R, true),
        ("znak", 0, F, true), ("znaka", 0, F, true),
        ("znaci", 0, F, true), ("znakovi", 0, F, false),
        ("naglasak", 0, R, true), ("naglaska", 0, R, true),
        ("uvod", 0, R, true), ("uvoda", 0, R, true),
        ("zaseban", 0, R, true), ("zasebno", 0, R, true),
        ("taj", 0, F, true), ("ta", 0, F, true),
        ("nastavak", 0, R, true), ("nastavka", 0, R, true),
        ("nastava", 0, F, true),
        ("mali", 0, F, true), ("mala", 0, F, true),
        ("savjet", 0, R, true), ("savjeta", 0, R, true),
        ("kraj", 0, F, true),
        ("spajanje", 0, R, true), ("spajati", 0, R, true),
        ("spajam", 0, F, true),
        ("prazno", 0, F, true), ("prazan", 0, R, true),
        ("prostor", 0, R, true), ("prostora", 0, R, true),
        ("regija", 0, F, true), ("redu", 0, F, true),
        ("pozicija", 1, R, true), ("poziciju", 1, R, true),
        ("način", 0, R, true), ("načina", 0, R, true),
        ("šum", 0, F, true),
        ("disanje", 0, R, true), ("disati", 0, R, true),
        ("dišem", 0, F, true),
        ("umetanje", 0, R, false),
        // Not taken by the new entries: the verbs of the homographs
        ("namještaju", 1, R, true), ("uvodi", 1, R, false),
        ("načinio", 1, R, false), ("pauza", 0, R, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
            for vowel in &vowels {
                assert!(vowel.stressed || !vowel.is_long, "{language:?} {text}");
            }
        }
    }
}

/// A Croatian tester's list of 2026-12-08 (ISSUES.md I-35): započeto,
/// otključan, zaključan, heroj, zec, zečevi, with every form of each. HJP
/// agrees with the tester on every word.
#[test]
fn a_croatian_testers_accents_of_2026_12_08() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        // HJP zȁpočēt, zȁpočeo; the infinitive and the imperative stay
        ("započeto", 0, F, false), ("započet", 0, F, false),
        ("započeta", 0, F, false), ("započetog", 0, F, false),
        ("započeo", 0, F, false), ("započela", 0, F, false),
        ("započeti", 1, R, false), ("započni", 1, R, false),
        // HJP ȍtključān, zȁključān; otkljùčati, zakljùčati
        ("otključan", 0, F, false), ("otključano", 0, F, false),
        ("otključanog", 0, F, false), ("otključati", 1, R, false),
        ("zaključan", 0, F, false), ("Zaključano", 0, F, false),
        ("zaključanih", 0, F, false), ("zaključati", 1, R, false),
        // HJP hèrōj, herója; the tester: long on ro in the other cases
        ("heroj", 0, R, false), ("heroja", 1, R, true),
        ("heroju", 1, R, true), ("herojem", 1, R, true),
        ("heroji", 1, R, true), ("herojima", 1, R, true),
        ("herojski", 0, R, false), ("herojstvo", 1, R, true),
        // HJP zȇc, zȅčevi; zečev and the possessive adjective like them
        ("zec", 0, F, true), ("zeca", 0, F, true),
        ("zečevi", 0, F, false), ("zečevima", 0, F, false),
        ("zečeve", 0, F, false), ("zečev", 0, F, false),
        ("zečevo", 0, F, false),
        // Not taken by the new entries
        ("heroina", 2, R, true),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
    }
}

/// A Croatian tester's second list of 2026-12-10 (ISSUES.md I-43): the words
/// marked in copied texts and a list, with the syllable and where it is long
/// from the tester, the tone (and the length under a single mark) from HJP.
/// Where the tester departs from HJP, docs/formant.md ("Stress") names it.
#[test]
fn a_croatian_testers_accents_of_2026_12_10() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("druženje", 0, R, true), ("druženja", 0, R, true), ("status", 0, R, true),
        ("statusa", 0, R, true), ("vjernik", 0, F, true), ("vjernici", 0, F, true),
        ("Vjernica", 0, F, true), ("šutjeti", 0, R, true), ("šutim", 0, R, true),
        ("šutnjom", 0, R, true), ("naprava", 0, F, true), ("zamjenu", 0, F, true),
        ("stranku", 0, F, true), ("stranaka", 0, F, true), ("vlasništvo", 0, F, true),
        ("savjest", 0, R, true), ("savjesti", 0, R, true), ("pravo", 0, R, true),
        ("zastavama", 0, F, true), ("smetati", 0, R, true), ("smeta", 0, F, true),
        ("jak", 0, F, true), ("jakom", 0, F, true), ("napad", 0, R, true), ("pravdu", 0, F, true),
        ("pravdati", 0, F, true), ("spol", 0, F, true), ("spolovi", 0, R, true),
        ("buđenja", 0, R, true), ("mržnju", 0, R, true), ("mir", 0, F, true), ("mira", 0, F, true),
        ("nalik", 0, R, true), ("hrabar", 0, R, true), ("hrabri", 0, F, true), ("juhe", 0, R, true),
        ("pust", 0, F, true), ("pusto", 0, F, true), ("revno", 0, F, true), ("drage", 0, F, true),
        ("davnim", 0, F, true), ("narod", 0, R, true), ("lopovi", 0, R, true), ("križ", 0, F, true),
        ("križa", 0, R, true), ("križali", 0, R, true), ("križam", 0, F, true),
        ("ruci", 0, R, true), ("čin", 0, F, true), ("krvnu", 0, F, true), ("gležanj", 0, F, true),
        ("plaćanja", 0, R, true), ("štednja", 0, R, true), ("cilj", 0, F, true),
        ("razvoj", 0, R, true), ("razlika", 0, R, true), ("rječnike", 0, F, true),
        ("prirodna", 0, R, true), ("fazi", 0, R, true), ("kodu", 0, F, true), ("gradu", 0, F, true),
        ("opasnost", 1, R, true), ("anksioznost", 2, R, true), ("kriterij", 1, R, true),
        ("kriterijima", 1, R, true), ("svjetonazoru", 2, R, true), ("primjerak", 0, R, true),
        ("primjerka", 0, R, true), ("pojedinci", 2, R, true), ("pojedinačno", 2, R, false),
        ("komunjara", 1, R, false), ("ustaštvo", 1, R, false), ("vjerodostojnost", 2, R, false),
        ("siromaštvu", 2, R, true), ("raspolaganju", 2, R, true), ("simboliku", 1, R, false),
        ("rekvizit", 1, R, false), ("rekvizita", 2, R, true), ("junak", 0, R, false),
        ("junaka", 1, R, true), ("junaci", 1, R, true), ("junaštvo", 1, R, true),
        ("muškaraca", 1, R, true), ("jugonostalgičara", 3, R, false), ("etikete", 2, R, true),
        ("rečenicu", 1, R, false), ("Evanđelje", 1, R, false), ("rukav", 0, R, false),
        ("rukava", 1, R, true), ("rukavima", 1, R, true), ("dobrote", 1, R, false),
        ("kavani", 1, R, false), ("udobnosti", 1, R, true), ("pjevačica", 1, R, false),
        ("političara", 1, R, false), ("mjenjačnica", 1, R, false), ("varijanta", 2, R, false),
        ("inačica", 1, R, false), ("nedostatak", 2, R, true), ("nedostaci", 2, R, true),
        ("nedostataka", 2, R, true), ("karaktera", 1, R, false), ("potrošnja", 1, R, true),
        ("foneme", 1, R, true), ("fonem", 0, R, false), ("slogan", 0, R, false),
        ("sloganima", 1, R, true), ("preuzimanju", 1, R, false), ("nestabilnost", 2, R, true),
        ("Božansko", 1, R, false), ("samoproglašenih", 2, R, false), ("anksiozan", 0, F, false),
        ("gospodo", 0, F, false), ("vjerojatno", 0, F, false), ("natjecanje", 0, R, false),
        ("tragedija", 0, R, false), ("element", 0, R, false), ("bezgranično", 0, F, false),
        ("podržana", 0, F, false), ("parametara", 0, F, false), ("centimetre", 0, R, false),
        ("pokušavaš", 1, R, false),
        ("zamišljam", 0, R, false), ("naviru", 0, R, false), ("kamenjuju", 0, F, false),
        ("prikovale", 0, R, false), ("govorim", 0, R, false), ("razgovaramo", 1, R, false),
        ("izgubljen", 0, R, false), ("izgovoreni", 1, R, false), ("određenih", 0, R, false),
        ("pomaknemo", 0, R, false), ("završim", 0, R, false), ("iznenađeni", 1, R, false),
        ("razočaran", 1, R, false), ("frustriran", 0, R, false), ("obaviti", 0, R, false),
        ("poginuti", 0, R, false), ("podsjetiti", 0, R, false), ("nakupile", 0, R, false),
        ("natjerati", 0, R, true), ("raspravljati", 0, R, true), ("namijenjene", 0, R, false),
        ("pročitajte", 0, R, false), ("pročitam", 1, R, false),
        ("zavirite", 1, R, true), ("usudila", 1, R, true),
        ("prepoznajemo", 1, R, false), ("ogovaranja", 2, R, true), ("komentarišu", 2, R, false),
        ("suprotstaviti", 1, R, false), ("Severina", 2, R, true), ("Severinu", 2, R, true),
        ("Severinina", 2, R, true), ("Seve", 0, R, true),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // The present shifts back, and nìjedan is the same in the three
        // languages (the maintainer, ISSUES.md I-44 and I-199)
        #[rustfmt::skip]
        let shifted: &[(&str, usize, Accent, bool)] =
            &[("zagovaram", 1, R, false), ("protivim", 0, R, false), ("nijedan", 0, R, false), ("nijednoj", 0, R, false)];
        for &(text, stress, tone, long_vowel) in shifted {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // In a clause: the locative after a preposition (u grádu, u míru), and
        // the third person of a verb whose Croatian present shifts against the
        // command at the head of a clause (Rat zàvrši, da zàvrši, ali ne
        // zàvrši; Zavŕši! and Ne izgúbi nadu stay). A second command after a
        // conjunction in a clause that opened with one, and a command after
        // "samo" or "slobodno" opening the clause or after "molim vas", stay
        // commands (the review of the round: Otvori postavke i isključi
        // obavijesti), while On samo ùključi, On vas ùključi are the present
        #[rustfmt::skip]
    let in_clause: &[(&str, usize, Accent, bool)] = &[
        ("u gradu", 1, R, true), ("u miru", 1, R, true),
        ("Rat završi", 1, R, false), ("da završi prije dnevnika", 1, R, false),
        ("ali ne završi nužno", 3, R, false), ("On uključi svjetlo", 1, R, false),
        ("da podijeli", 1, R, false),
        ("Završi", 1, R, true), ("Ne izgubi nadu", 2, R, false), ("Uključi svjetlo", 1, R, true),
        ("Otvori postavke i isključi obavijesti", 8, R, true), ("Pritisni tipku i uključi zvuk", 7, R, true),
        ("Odaberi datoteku i podijeli je", 10, R, true), ("Samo isključi zvuk", 3, R, true),
        ("Molim vas proslijedi poruku", 4, R, true), ("Molim te proslijedi poruku", 4, R, true),
        ("Uključi svjetlo i isključi zvuk", 7, R, true), ("On samo uključi svjetlo", 3, R, false),
        ("On vas uključi u razgovor", 2, R, false), ("Ivan dođe i uključi svjetlo", 5, R, false),
        ("Nakon napada", 2, R, true), ("Bojim se napada", 3, R, true), ("On me napada", 2, R, false),
        ("On me stalno napada", 4, R, false), ("Neću se pravdati", 3, Accent::Falling, true),
        ("Novi korisnik dođe i uključi svjetlo", 8, R, false), ("Kliknite na gumb i uključi zvuk", 7, R, true),
    ];
        for &(text, stress, tone, long_vowel) in in_clause {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // Left as they were: words of another kind spelled like a form of the
        // list (the verb napraviti, pustiti, razlikovati, usud,
        // zamjenik, karakterističan), and pojedinaca, which the tester left
        // unmarked; stranci and elementaran the tester asked for on 2026-12-11
        // (a_croatian_testers_accents_of_2026_12_11)
        #[rustfmt::skip]
    let unchanged: &[(&str, usize, Accent, bool)] = &[
        ("pusti", 0, Accent::Neutral, false), ("razlikovati", 0, R, true), ("usud", 0, Accent::Neutral, false),
        ("zamjenik", 0, R, false), ("karakterističan", 3, R, false),
        ("pojedinaca", 2, R, false), ("tragedijski", 1, R, false), ("tragedijskog", 1, R, false),
        ("svjetonazorski", 2, R, false), ("svjetonazorskih", 2, R, false),
    ];
        for &(text, stress, tone, long_vowel) in unchanged {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
    }
}

/// The Croatian tester's fourth list, 2026-12-11 (ISSUES.md I-51), and the
/// words they heard wrong in the questions file of 2026-12-10 (answer 17):
/// every form, the tone HJP's; tuga falling, Kristijan's every form on the
/// first syllable, oblíci in the plural only. Serbian and Bosnian since I-87.
#[test]
fn a_croatian_testers_accents_of_2026_12_11() {
    const N: Accent = Accent::Neutral;
    #[rustfmt::skip]
    let cases: &[(&str, usize, Accent, bool)] = &[
        ("Kristijan", 0, R, false), ("Kristijana", 0, R, false), ("kristijanu", 0, R, false),
        ("Kristijanom", 0, R, false), ("Kristijanovim", 0, R, false), ("Kristijanova", 0, R, false),
        ("tuga", 0, F, true), ("tuge", 0, F, true), ("tuzi", 0, F, true), ("tugom", 0, F, true),
        ("zgrožen", 0, F, true), ("zgroženi", 0, F, true), ("zgroženih", 0, F, true),
        ("grozno", 0, F, true), ("grozan", 0, F, true), ("grozna", 0, F, true), ("groznog", 0, F, true),
        ("elipsa", 1, R, false), ("elipse", 1, R, false), ("elipsom", 1, R, false),
        ("naslov", 0, R, true), ("naslova", 0, R, true), ("naslovima", 0, R, true),
        ("promatram", 0, R, false), ("promatraš", 0, R, false), ("promatraju", 1, R, true),
        ("nasilje", 0, R, true), ("nasilja", 0, R, true), ("nasiljem", 0, R, true),
        ("tema", 0, R, true), ("teme", 0, R, true), ("temom", 0, R, true), ("temama", 0, R, true),
        ("postavljati", 0, R, false), ("postavljam", 0, R, false), ("postavljaju", 0, R, false),
        ("postaviti", 0, R, false), ("postavim", 0, R, false), ("postavila", 0, R, false),
        ("postavljen", 0, R, false), ("postavljanje", 0, R, false),
        ("povijest", 0, F, true), ("povijesti", 0, F, true), ("poviješću", 0, F, true),
        ("stvarno", 0, F, true), ("stvaran", 0, F, true), ("stvarna", 0, F, true), ("stvarnim", 0, F, true),
        ("zaboravljaju", 1, R, false), ("zaboravljati", 1, R, false), ("zaboravljam", 1, R, false),
        ("pozoran", 0, R, true), ("pozorno", 0, R, true), ("pozorni", 0, R, true), ("pozornog", 0, R, true),
        ("pridjev", 0, R, true), ("pridjeva", 0, R, true), ("pridjevima", 0, R, true),
        ("naglašeni", 0, R, false), ("naglašen", 0, R, false), ("naglašenog", 0, R, false),
        ("padež", 0, R, true), ("padeža", 0, R, true), ("padežem", 0, R, true), ("padežima", 0, R, true),
        ("oblici", 1, R, true), ("oblicima", 1, R, true), ("oblike", 1, R, true),
        ("nijedanput", 2, R, false), ("ugrađenom", 0, R, false), ("ugrađen", 0, R, false),
        ("dopuna", 0, F, false), ("dopune", 0, F, false), ("dopunom", 0, F, false),
        ("popis", 0, R, true), ("popisa", 0, R, true), ("popisima", 0, R, true),
        ("primjer", 0, R, true), ("primjera", 0, R, true), ("primjerima", 0, R, true),
        ("opis", 0, R, true), ("opisa", 0, R, true), ("opisima", 0, R, true),
        ("množina", 1, R, false), ("množini", 1, R, false), ("množinom", 1, R, false),
        ("elementaran", 0, F, false), ("elementarno", 0, F, false), ("elementarnih", 0, F, false),
        ("stranci", 0, R, true), ("stranac", 0, R, true), ("stranca", 0, R, true), ("stranaca", 0, F, true),
        ("naziv", 0, R, true), ("naziva", 0, R, true), ("nazivima", 0, R, true),
        ("genitiv", 0, F, false), ("genitivu", 0, F, false), ("dativ", 0, R, true), ("dativu", 0, R, true),
        ("akuzativ", 0, F, false), ("akuzativu", 0, F, false), ("lokativ", 0, F, false),
        ("vokativ", 0, F, false), ("nominativ", 0, F, false), ("nominativu", 0, F, false),
        ("instrumental", 2, R, false), ("instrumentalu", 2, R, false),
        ("Severina", 2, R, true), ("severina", 2, R, true),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress, tone, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // At the head of a clause and in a sentence
        #[rustfmt::skip]
    let in_clause: &[(&str, usize, Accent, bool)] = &[
        ("Kristijana nema", 0, R, false), ("Vidio sam Kristijana", 4, R, false),
        ("u svim oblicima", 3, R, true), ("To je duboka tuga", 5, F, true),
        // the noun dȍpuna inside a clause; at its head the imperative of
        // dopuniti, as before (the review of I-51)
        ("Nema dopune", 2, F, false),
    ];
        for &(text, stress, tone, long_vowel) in in_clause {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // The singular of oblik stays (the maintainer's decision), and the
        // verbs beside the new entries keep their accents
        #[rustfmt::skip]
    let unchanged: &[(&str, usize, Accent)] = &[
        ("oblik", 0, N), ("obliku", 0, N), ("oblikom", 0, N), ("ostaviti", 0, R), ("promatrati", 1, R),
        ("Dopuni tekst", 0, N),
    ];
        for &(text, stress, tone) in unchanged {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[stress].stressed && vowels[stress].accent == tone, "{language:?} {text}");
        }
    }
}

/// vremena and imena, the genitive singular on the first syllable and the
/// plural on the second (the Croatian tester, 2026-12-10, ISSUES.md I-52;
/// HJP vrȅmena, vremèna, vreména; ȉmena, imèna, iména): the singular unless
/// the clause shows the plural. Serbian and Bosnian since I-87.
#[test]
fn vremena_and_imena_by_number() {
    // (text, the word's first nucleus, plural, long)
    #[rustfmt::skip]
    let cases: &[(&str, usize, bool, bool)] = &[
        ("Imam li vremena", 3, false, false), ("malo vremena", 2, false, false),
        ("Imali su vremena", 4, false, false), ("s vremena na vrijeme", 0, false, false),
        ("nečijeg imena", 3, false, false), ("bez imena", 1, false, false), ("vremena", 0, false, false),
        ("Kakva su vremena", 3, true, false), ("Vremena su teška", 0, true, false),
        ("u ova vremena", 3, true, false), ("dobra stara vremena", 4, true, false),
        ("glagolska vremena", 3, true, false), ("poznata imena", 3, true, false),
        ("uz imena članova", 1, true, false), ("recesijska vremena", 4, true, false),
        ("svih vremena", 1, true, true), ("glagolskih vremena", 3, true, true),
        ("pet imena", 1, true, true), ("nekoliko imena", 4, true, true),
        // su after a word of quantity, and ona "she" (the review of I-52)
        ("Puno vremena su proveli", 2, false, false), ("Malo vremena su imali", 2, false, false),
        ("Ona vremena nema", 2, false, false), ("u ona vremena", 3, true, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, at, plural, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            let stress = at + usize::from(plural);
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert!(!vowels[at + 1 - usize::from(plural)].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, if plural { R } else { F }, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        for (text, stress, tone) in
            [("vremenu", 0, F), ("vremenom", 0, F), ("imenom", 0, F), ("vremenima", 1, R), ("imenima", 1, R)]
        {
            let vowels = nuclei(&read(&frontend, text));
            assert!(
                vowels[stress].stressed && vowels[stress].accent == tone && !vowels[stress].is_long,
                "{language:?} {text}"
            );
        }
    }
}

/// prava, pravo, pravu, pravom: the adjective prȃvī before the noun it
/// agrees with, the noun právo elsewhere (a Croatian tester's answer of
/// 2026-12-10, ISSUES.md I-53; HJP). Serbian and Bosnian since I-87.
#[test]
fn the_adjective_prav_before_a_noun() {
    // (text, the nucleus of the form, adjective)
    #[rustfmt::skip]
    let cases: &[(&str, usize, bool)] = &[
        ("To je prava stvar", 2, true), ("u pravom trenutku", 1, true), ("na pravom mjestu", 1, true),
        ("u pravo vrijeme", 1, true), ("pronaći pravu ljubav", 3, true), ("prava istina", 0, true),
        ("pravo ime", 0, true), ("Prava je šteta", 0, true), ("Pravo je čudo", 0, true),
        ("pravog prijatelja", 0, true), ("u pravoj mjeri", 1, true), ("pravih ljudi", 0, true),
        ("pravo na rad", 0, false), ("Imaš pravo", 2, false), ("ljudska prava", 2, false),
        ("prava i obveze", 0, false), ("s pravom kažemo", 0, false), ("prava radnika", 0, false),
        ("pravo glasa", 0, false), ("međunarodno pravo", 5, false), ("Ti si u pravu", 3, false),
        ("pravo koristiti", 0, false), ("Pravo je temelj države", 0, false), ("po pravu", 1, false),
        // a predicate past je, a governing noun, imati (the review of I-53)
        ("Pravo je ukinuto", 0, false), ("Pravo je sveto", 0, false), ("Pravo je opće", 0, false),
        ("Zaštita prava osoba", 3, false), ("Imaš pravo ovdje biti", 2, false),
        ("Imaš pravo malo odmoriti", 2, false), ("Ona je prava osoba", 3, true),
        ("Prava je sramota", 0, true),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, at, adjective) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[at].stressed && vowels[at].is_long, "{language:?} {text}");
            assert_eq!(vowels[at].accent, if adjective { F } else { R }, "{language:?} {text}");
        }
    }
}

/// The Croatian tester's two words of 2026-12-10, afternoon (ISSUES.md
/// I-48): ljubímci and nárudžba, long, in every form, the vocative and the
/// genitive plural of ljubimac included (HJP and Školski rječnik have them
/// on the first syllable); the feminine ljubìmica and narudžbènica as the
/// dictionaries have them. The verb ljȗbīm as before. Serbian and Bosnian
/// since I-87.
#[test]
fn ljubimci_and_narudzba_are_long_in_every_form() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, bool)] = &[
        ("ljubimac", 1, true), ("ljubimca", 1, true), ("ljubimcu", 1, true), ("ljubimče", 1, true),
        ("ljubimcem", 1, true), ("ljubimci", 1, true), ("ljubimaca", 1, true), ("ljubimcima", 1, true),
        ("ljubimce", 1, true), ("Ljubimci", 1, true), ("LJUBIMCI", 1, true),
        ("ljubimica", 1, false), ("ljubimice", 1, false), ("ljubimicom", 1, false), ("ljubimicama", 1, false),
        ("narudžba", 0, true), ("narudžbe", 0, true), ("narudžbi", 0, true), ("narudžbu", 0, true),
        ("narudžbo", 0, true), ("narudžbom", 0, true), ("narudžbama", 0, true), ("narudžaba", 0, true),
        ("Narudžba", 0, true), ("NARUDŽBA", 0, true),
        ("narudžbenica", 2, false), ("narudžbenicu", 2, false), ("narudžbenicama", 2, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, R, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // In a sentence, and the verb ljubiti, which a stem would have taken
        let vowels = nuclei(&read(&frontend, "Kućni ljubimci su dobrodošli"));
        assert!(vowels[3].stressed && vowels[3].is_long && vowels[3].accent == R);
        let vowels = nuclei(&read(&frontend, "Vaša narudžba je poslana"));
        assert!(vowels[2].stressed && vowels[2].is_long && vowels[2].accent == R);
        for verb in ["ljubim", "ljubimo"] {
            let vowels = nuclei(&read(&frontend, verb));
            assert!(vowels[0].stressed && vowels[0].is_long, "{language:?} {verb}");
        }
    }
}

/// The maintainer's word of 2026-12-10, evening (ISSUES.md I-49):
/// pozórnost, the second syllable long, in every form, and nepozórnost;
/// pozórnica as HJP and Školski rječnik have it. The adjective as before.
/// Serbian and Bosnian since I-87.
#[test]
fn pozornost_is_long_on_the_second_syllable() {
    #[rustfmt::skip]
    let cases: &[(&str, usize)] = &[
        ("pozornost", 1), ("pozornosti", 1), ("pozornošću", 1), ("pozornostima", 1),
        ("Pozornost", 1), ("POZORNOST", 1),
        ("nepozornost", 2), ("nepozornosti", 2), ("nepozornošću", 2),
        ("pozornica", 1), ("pozornice", 1), ("pozornici", 1), ("pozornicu", 1), ("pozornicom", 1),
        ("pozornicama", 1),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, R, "{language:?} {text}");
            assert!(vowels[stress].is_long, "{language:?} {text}");
        }
        let vowels = nuclei(&read(&frontend, "Molim vašu pozornost"));
        assert!(vowels[5].stressed && vowels[5].is_long && vowels[5].accent == R);
        for adjective in ["pozoran", "pozorno", "pozorni"] {
            assert!(nuclei(&read(&frontend, adjective))[0].stressed, "{language:?} {adjective}");
        }
    }
}

/// The Croatian tester's three words of 2026-12-11, evening (ISSUES.md
/// I-57): nápredak, nápretka, long on the first syllable, and pakéta, long
/// on the second, in every form; the bare paket stays pàket, as HJP and
/// Školski rječnik have it (the maintainer's decision); pakètić and
/// nàpredovati as the two dictionaries have them. Serbian and Bosnian since
/// I-87.
#[test]
fn napredak_and_paket_follow_the_tester_in_every_form() {
    #[rustfmt::skip]
    let cases: &[(&str, usize, bool)] = &[
        ("napredak", 0, true), ("napretka", 0, true), ("napretku", 0, true), ("napretkom", 0, true),
        ("napretci", 0, true), ("napreci", 0, true), ("napredaka", 0, true), ("napretke", 0, true),
        ("napretcima", 0, true), ("naprecima", 0, true), ("Napredak", 0, true), ("NAPRETKA", 0, true),
        ("paketa", 1, true), ("paketu", 1, true), ("paketom", 1, true), ("paketi", 1, true),
        ("pakete", 1, true), ("paketima", 1, true), ("Paketi", 1, true), ("PAKETA", 1, true),
        ("paketić", 1, false), ("paketića", 1, false), ("paketiću", 1, false), ("paketićem", 1, false),
        ("paketići", 1, false), ("paketiće", 1, false), ("paketićima", 1, false),
        ("napredovati", 0, false), ("napredovao", 0, false), ("napredovala", 0, false),
        ("napredovanje", 0, false), ("napredovanja", 0, false), ("napredujem", 0, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, stress, long_vowel) in cases {
            let vowels = nuclei(&read(&frontend, text));
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, R, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
        // The bare paket on the first syllable, short, as before, in any letters
        for word in ["paket", "Paket", "PAKET"] {
            let vowels = nuclei(&read(&frontend, word));
            assert!(vowels[0].stressed && !vowels[0].is_long, "{language:?} {word}");
        }
        // In a sentence
        let vowels = nuclei(&read(&frontend, "Vidim napredak"));
        assert!(vowels[2].stressed && vowels[2].is_long && vowels[2].accent == R);
        let vowels = nuclei(&read(&frontend, "Nema napretka"));
        assert!(vowels[2].stressed && vowels[2].is_long && vowels[2].accent == R);
        let vowels = nuclei(&read(&frontend, "Poslao sam dva paketa"));
        assert!(vowels[6].stressed && vowels[6].is_long && vowels[6].accent == R);
        let vowels = nuclei(&read(&frontend, "Stigao je paket"));
        assert!(vowels[4].stressed && !vowels[4].is_long);
        // The adjective paketni keeps the first syllable, short (napredan is
        // nápredan since I-58)
        for word in ["paketni", "paketnog"] {
            let vowels = nuclei(&read(&frontend, word));
            assert!(vowels[0].stressed && !vowels[0].is_long, "{language:?} {word}");
        }
    }
}

/// A word that is only a name is the name in any case (ISSUES.md I-36, the
/// maintainer's rule of 2026-12-08: katić = Katić = KATIĆ); a name spelled
/// like a common word is the name only with a capital inside a sentence.
#[test]
fn a_word_that_is_only_a_name_is_the_name_in_any_case() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        // Kátić, Rovínj, Knȋn, Velèbit: no form of theirs is a common word
        for (small, capital, caps) in [
            ("katić", "Katić", "KATIĆ"),
            ("u rovinju", "u Rovinju", "U ROVINJU"),
            ("iz knina", "iz Knina", "IZ KNINA"),
            ("velebit", "Velebit", "VELEBIT"),
        ] {
            let name = phones_of(&read(&frontend, capital));
            assert_eq!(phones_of(&read(&frontend, small)), name, "{language:?} {small}");
            assert_eq!(phones_of(&read(&frontend, caps)), name, "{language:?} {caps}");
        }
        let vowels = nuclei(&read(&frontend, "katić"));
        assert!(vowels[0].stressed && vowels[0].is_long && vowels[0].accent == R, "{language:?}");
        // Bȃr and bar, Prózor and prozor, Púla and pȕla (HJP); neda, ne da
        // written as one word. The window is HJP's prózor too since
        // 2026-12-17 (a Croatian tester, I-76), like the town
        for (small, capital) in
            [("u baru", "u Baru"), ("u prozoru", "u Prozoru"), ("u puli", "u Puli"), ("da neda", "da Neda")]
        {
            if small == "u prozoru" {
                assert_eq!(phones_of(&read(&frontend, small)), phones_of(&read(&frontend, capital)));
                continue;
            }
            assert_ne!(
                phones_of(&read(&frontend, small)),
                phones_of(&read(&frontend, capital)),
                "{language:?} {small}"
            );
        }
        assert_eq!(phones_of(&read(&frontend, "ZATVORI PROZOR")), phones_of(&read(&frontend, "zatvori prozor")));
    }
    // vera is a common word in Serbian (Vȇra, vȅra)
    let frontend = Frontend::new(Language::Serbian);
    assert_ne!(phones_of(&read(&frontend, "u veri")), phones_of(&read(&frontend, "u Veri")));
}

/// Collected homographs use nearby grammatical cues
#[test]
fn collected_homographs_use_nearby_grammatical_cues() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, usize, Accent, bool)] = &[
        ("Tu sam", 0, 0, F, true), ("sa mnom", 1, 0, F, false),
        ("Događaju se promjene", 0, 1, R, true),
        ("Promjene se često događaju", 3, 1, R, true),
        ("Promjene se uglavnom događaju", 3, 1, R, true),
        ("o događaju", 1, 0, F, false),
        ("o tom novom događaju se govori", 3, 0, F, false),
        ("prema događaju", 1, 0, F, false),
        ("tom događaju", 1, 0, F, false),
        ("Oni osjećaju bol", 1, 0, R, false),
        ("Potom osjećaju bol", 1, 0, R, false),
        ("o neobičnom osjećaju", 2, 0, F, false),
        ("Kiša pada", 1, 0, F, false),
        ("nakon pada", 1, 0, F, true),
        ("zbog naglog pada", 2, 0, F, true),
        ("o padu", 1, 0, R, true),
        ("o naglom padu", 2, 0, R, true),
        ("u nebesa", 1, 1, R, false),
        ("s nebesa", 1, 1, R, true),
        ("iz visokih nebesa", 2, 1, R, true),
        ("zgrada ministarstva", 1, 2, R, true),
        ("dva ministarstva", 1, 2, R, true),
        ("pet ministarstva", 1, 1, R, false),
        ("nekoliko ministarstava", 1, 1, R, false),
        ("drugih ministarstva", 1, 1, R, false),
        ("citirani navodi", 1, 0, R, true),
        ("grana stabla", 1, 0, R, true),
        ("dva stabla", 1, 0, R, true),
        ("pet stabla", 1, 0, R, true),
        ("nekoliko stabala", 1, 1, R, true),
        ("visokih stabla", 1, 0, R, true),
        ("pet stàbla", 1, 0, R, false),
        ("Stáblo", 0, 0, R, true),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, stress, tone, long_vowel) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert_eq!(stressed_count(&vowels), 1, "{language:?} {text}");
            assert!(vowels[stress].stressed, "{language:?} {text}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {text}");
            assert_eq!(vowels[stress].is_long, long_vowel, "{language:?} {text}");
        }
    }
}

/// Collected accent corrections respect explicit and user choices
#[test]
fn collected_accent_corrections_respect_explicit_and_user_choices() {
    for language in THREE {
        let mut frontend = Frontend::new(language);
        assert!(nuclei(&read(&frontend, "mnȏm"))[0].is_long);
        // The requested short mnom, in the three languages since I-199
        assert!(!nuclei(&read(&frontend, "mnom"))[0].is_long);
        assert!(!nuclei(&read(&frontend, "tȕ"))[0].is_long);
        assert!(nuclei(&read(&frontend, "o dogáđaju"))[2].is_long);
        assert!(!nuclei(&read(&frontend, "s nebèsa"))[1].is_long);
        assert!(nuclei(&read(&frontend, "pet ministárstva"))[3].is_long);
        assert!(!nuclei(&read(&frontend, "nakon pȁda"))[2].is_long);
        assert_eq!(nuclei(&read(&frontend, "o pȃdu"))[1].accent, F);
        frontend.set_user_lexicon(user(r#"{"entries":[{"word":"mn^o:m"},{"word":"dog/a:đaju"},{"word":"neb/esa"},{"word":"minist/a:rstva"},{"word":"p^ada"},{"word":"st/abla"}]}"#));
        assert!(nuclei(&read(&frontend, "sa mnom"))[1].is_long);
        assert!(nuclei(&read(&frontend, "o događaju"))[2].is_long);
        assert!(!nuclei(&read(&frontend, "s nebesa"))[1].is_long);
        assert!(nuclei(&read(&frontend, "pet ministarstva"))[3].is_long);
        assert!(!nuclei(&read(&frontend, "nakon pada"))[2].is_long);
        assert!(!nuclei(&read(&frontend, "pet stabla"))[1].is_long);
    }
}

/// A clause read with letter sounds, as text.
fn sounds(frontend: &Frontend, text: &str) -> String {
    phones_of(&frontend.process(&chars(text), Punctuation::Period, true))
}

/// A clause read with letter names, as text.
fn names(frontend: &Frontend, text: &str) -> String {
    phones_of(&read(frontend, text))
}

/// A lone consonant letter is its sound in letter-sound mode
#[test]
fn a_lone_consonant_letter_is_its_sound_in_letter_sound_mode() {
    let croatian = Frontend::new(Language::Croatian);
    // The consonant and a stressed schwa, a full word of its own
    assert_eq!(sounds(&croatian, "Obrisano B"), "'obrisano b'ə");
    assert_eq!(sounds(&croatian, "B obrisano"), "b'ə 'obrisano");
    assert_eq!(sounds(&croatian, "veliko slovo Č"), "v'eliko sl'ovo č'ə");
    assert_eq!(sounds(&croatian, "Obrisano s"), "'obrisano s'ə");
    assert_eq!(sounds(&croatian, "Obrisano nj"), "'obrisano nj'ə");
    // Names in name mode; a digraph alone is one letter
    assert_eq!(names(&croatian, "Obrisano B"), "'obrisano b'e");
    assert_eq!(names(&croatian, "Obrisano nj"), "'obrisano 'enj");
    // Prepositions, abbreviations, compounds and the foreign letters are
    // read as in name mode
    for text in ["s njom", "S tobom", "k meni", "USB", "s.a.r.s.", "S-klasa", "x", "Obrisano a"] {
        assert_eq!(sounds(&croatian, text), names(&croatian, text), "{text}");
    }

    let serbian = Frontend::new(Language::Serbian);
    assert_eq!(sounds(&serbian, "Обрисано Њ"), "'obrisano nj'ə");
    assert_eq!(names(&serbian, "Обрисано Њ"), "'obrisano nj'e:");
}

/// The maintainer's report of 2026-11-25: HSignal is H Signal, not one word
/// hsignal, and ESignal is stressed on its si. One capital before a word
/// written with a capital is a letter of its own, read like the letter of a
/// designation; abbreviations with a case ending stay one word.
#[test]
fn one_capital_before_a_capitalized_word_is_a_letter() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let frontend = Frontend::new(language);
        // Two words, the first a stressed letter (in Slovenian too, where a
        // lone h written apart would be the preposition, and for a vowel,
        // which written apart could be a conjunction: I Cloud)
        for text in ["HSignal", "ESignal", "Pokreni HSignal", "EUprava", "ICloud", "JBuilder", "VActor"] {
            let utterance = read(&frontend, text);
            assert_eq!(word_starts(&utterance), text.split(' ').count() + 1, "{language:?} {text}");
            let letter = word_nuclei(&utterance, last_word(&utterance) - 1);
            assert!(letter[0].stressed, "{language:?} {text}");
        }
        for text in [
            "TVGuide", "PDFom", "SMSati", "CDom", "TVom", "TVima", "CDovima", "PCovski", "TVjem", "PCjevske", "BiH",
            "OKej", "Ljubav", "iPhone",
        ] {
            require_one_word(&read(&frontend, text), &format!("{language:?} {text}"));
        }
    }
    // In Croatian the same as the letter written apart, in both modes, and
    // ESignal with the stress of signal, on its si
    let croatian = Frontend::new(Language::Croatian);
    for (text, apart) in [("HSignal", "H Signal"), ("ESignal", "E Signal"), ("Pokreni HSignal", "Pokreni H Signal")] {
        assert_eq!(names(&croatian, text), names(&croatian, apart), "{text}");
        assert_eq!(sounds(&croatian, text), sounds(&croatian, apart), "{text}");
    }
    let signal = word_nuclei(&read(&croatian, "ESignal"), 1);
    assert!(signal[0].stressed && signal[0].accent == R, "ESignal");
}

/// The letters of a designation are letters, whatever word they spell
///
/// A listener's report of November 2026: "Marjan A17", a cell's contents and
/// its address as a screen reader says them, was heard as "Marijana 17", and
/// the hours of a clock time ran into its minutes. The number converter leaves
/// marks in the text (`crate::text::marks`): U+FDD1 after the letters of a
/// designation, U+FDD0 where a short pause belongs.
#[test]
fn the_letters_of_a_designation_are_letters_whatever_word_they_spell() {
    let hr = Frontend::new(Language::Croatian);
    // A small a is the conjunction and leans on the number
    assert_eq!(sounds(&hr, "Marjan a sedamnaest"), "m'arjan a sed'amnaest");
    assert_eq!(sounds(&hr, "Marjan A\u{FDD1} sedamnaest"), "m'arjan 'a sed'amnaest");
    // The vowels that are words of their own: a, i, o, u
    assert_eq!(sounds(&hr, "Ćelija I\u{FDD1} pet"), "ć'elija 'i p'e:t");
    assert_eq!(sounds(&hr, "U\u{FDD1} dvadeset jedan"), "'u dv'a:deset j'edan");
    assert_eq!(sounds(&hr, "O\u{FDD1} dva"), "'o dv'a:");
    // s and k at the head of a clause are prepositions (the s voiced by the
    // d after it); in a designation, letters
    assert_eq!(sounds(&hr, "S dvadeset dva"), "z dv'a:deset dv'a:");
    assert_eq!(sounds(&hr, "S\u{FDD1} dvadeset dva"), "s'ə dv'a:deset dv'a:");
    assert_eq!(sounds(&hr, "K\u{FDD1} pet"), "k'ə p'e:t");
    // One letter follows the spelling mode, like any lone letter; q, x and y are named in both
    assert_eq!(sounds(&hr, "B\u{FDD1} dva"), "b'ə dv'a:");
    assert_eq!(names(&hr, "B\u{FDD1} dva"), "b'e dv'a:");
    assert_eq!(names(&hr, "S\u{FDD1} dvadeset dva"), "'es dv'a:deset dv'a:");
    assert_eq!(sounds(&hr, "X\u{FDD1} pet"), "'iks p'e:t");
    assert_eq!(sounds(&hr, "W\u{FDD1} pet"), "d'uplo v'ə p'e:t");
    // Two letters are spelled by their names, also where they are a word
    assert_eq!(sounds(&hr, "NA pet"), "na p'e:t");
    assert_eq!(sounds(&hr, "NA\u{FDD1} pet"), "'en 'a p'e:t");
    assert_eq!(sounds(&hr, "DO\u{FDD1} pet"), "d'e 'o p'e:t");
    assert_eq!(sounds(&hr, "AB\u{FDD1} dvanaest"), "'a b'e dv'a:naest");
    assert_eq!(sounds(&hr, "NJ\u{FDD1} pet"), "'en j'e p'e:t");
    // A longer word before the mark is left to its own reading
    assert_eq!(sounds(&hr, "TOP\u{FDD1} deset"), sounds(&hr, "TOP deset"));
    // The marks are noncharacters. A private use character, which an icon
    // font can put into a button's label, is no mark: it separates words as
    // any unknown sign does
    assert_eq!(sounds(&hr, "NA\u{E011} pet"), sounds(&hr, "NA pet"));
    assert_eq!(sounds(&hr, "dvanaest \u{E010} trideset"), sounds(&hr, "dvanaest trideset"));
    let private_use = hr.process(&chars("dvanaest \u{E010} trideset"), Punctuation::Period, true);
    assert_eq!(split_at_breaks(&private_use).len(), 1);

    let sr = Frontend::new(Language::Serbian);
    assert_eq!(sounds(&sr, "Marjan A\u{FDD1} sedamnaest"), "m'arjan 'a sed'amnaest");
}

/// A short pause inside a clause splits it into parts
#[test]
fn a_short_pause_inside_a_clause_splits_it_into_parts() {
    let hr = Frontend::new(Language::Croatian);
    let breaks = |utt: &Utterance| -> Vec<u16> {
        utt.phones.iter().filter(|phone| phone.break_before).map(|phone| phone.word).collect()
    };
    let process = |text: &str, punct| hr.process(&chars(text), punct, true);

    // The mark is no word: the phones are those of the text without it
    let plain = process("Sastanak je u dvanaest trideset u uredu", Punctuation::Period);
    let mut marked = process("Sastanak je u dvanaest \u{FDD0} trideset u uredu", Punctuation::Period);
    assert_eq!(phones_of(&marked), phones_of(&plain));
    assert!(breaks(&plain).is_empty());
    assert_eq!(breaks(&marked), [4]);
    assert_eq!(split_at_breaks(&plain).len(), 1);

    // The parts: a continuation that only suspends the melody, then the rest
    // with the clause's own kind; words and syllables counted from each start
    marked.sentence_initial = true;
    let parts = split_at_breaks(&marked);
    assert_eq!(parts.len(), 2);
    assert_eq!(phones_of(&parts[0]), "s'astanak je u dv'a:naest");
    assert_eq!(phones_of(&parts[1]), "tr'i:deset u 'uredu");
    assert_eq!(parts[0].kind, ClauseKind::Continuation);
    assert!(parts[0].minor_break);
    assert!(!parts[0].continued);
    assert!(parts[0].sentence_initial);
    assert_eq!(parts[1].kind, ClauseKind::Statement);
    assert!(!parts[1].minor_break);
    assert!(parts[1].continued);
    assert!(!parts[1].sentence_initial);
    assert_eq!(parts[0].syllable_count + parts[1].syllable_count, marked.syllable_count);
    for part in &parts {
        assert_eq!(part.phones[0].word, 0);
        assert!(part.phones[0].word_start);
        let mut last = -1;
        for phone in &part.phones {
            assert!(!phone.break_before);
            assert!(phone.syllable >= 0);
            assert!(i32::from(phone.syllable) < part.syllable_count);
            assert!(phone.syllable >= last);
            last = phone.syllable;
        }
    }

    // The longer pause between two items (a cell's contents and its address)
    // splits the clause the same way and says which pause it is
    let items = process("dvanaest \u{FDD0} trideset \u{FDD2} A\u{FDD1} sedamnaest", Punctuation::Period);
    assert_eq!(breaks(&items), [1, 2]);
    let cell_parts = split_at_breaks(&items);
    assert_eq!(cell_parts.len(), 3);
    assert!(cell_parts[0].minor_break);
    assert!(!cell_parts[0].item_break);
    assert!(cell_parts[1].minor_break);
    assert!(cell_parts[1].item_break);
    assert!(!cell_parts[2].minor_break);
    assert!(!cell_parts[2].item_break);
    for part in &cell_parts {
        assert!(part.phones.iter().all(|phone| !phone.item_break));
    }
    assert!(parts.iter().all(|part| !part.item_break));

    // Three parts of a date; a question keeps its kind and its rise in the last part
    let date = process("desetog \u{FDD0} jedanaestog \u{FDD0} dvije tisuće dvadeset šeste", Punctuation::Question);
    let date_parts = split_at_breaks(&date);
    assert_eq!(date_parts.len(), 3);
    assert_eq!(date_parts[0].kind, ClauseKind::Continuation);
    assert_eq!(date_parts[1].kind, ClauseKind::Continuation);
    assert!(date_parts[1].continued);
    assert_eq!(date_parts[2].kind, ClauseKind::YesNoQuestion);
    // The word a question's peak sits on stays in its part: "Je li u dvanaest | trideset?"
    let li = process("Je li u dvanaest \u{FDD0} trideset", Punctuation::Question);
    assert_eq!(li.focus_word, 0);
    let li_parts = split_at_breaks(&li);
    assert_eq!(li_parts.len(), 2);
    assert_eq!(li_parts[0].focus_word, 0);
    assert_eq!(li_parts[1].focus_word, -1);

    // A pause with nothing before it, or nothing after it, is none
    assert!(breaks(&process("\u{FDD0} trideset", Punctuation::Period)).is_empty());
    assert!(breaks(&process("dvanaest \u{FDD0}", Punctuation::Period)).is_empty());
    // The pause stands before the first word made of what follows it: a
    // spelled designation
    let cell = process("Marjan \u{FDD0} AB\u{FDD1} dvanaest", Punctuation::Period);
    assert_eq!(phones_of(&cell), "m'arjan 'a b'e dv'a:naest");
    assert_eq!(breaks(&cell), [1]);
}

/// The user's accent files of single languages (2026-12-01): an entry of
/// `accents_hr.json` is Croatian without saying so, wins over the file for
/// every language in Croatian, and leaves Serbian to that file; an entry for
/// another language in it is refused, and the reason names the file.
#[test]
fn an_accent_file_of_a_language_wins_in_that_language() {
    let files = [
        ("accents.json", r#"{"entries":[{"word":"kontr/o:l*"},{"verb":"pogl/e:d=a"}]}"#, None),
        ("accents_hr.json", r#"{"entries":[{"word":"k^ontrol*"},{"verb":"p^ogled=a"}]}"#, Some(Language::Croatian)),
    ];
    let (lexicon, report) = UserLexicon::parse_files(&files);
    assert_eq!((report.words, report.verbs, report.rejected), (2, 2, 0));
    let mut croatian = Frontend::new(Language::Croatian);
    croatian.set_user_lexicon(Some(lexicon.clone()));
    assert_eq!(stressed_syllables(&read(&croatian, "kontrola")), [0]);
    assert_eq!(stressed_syllables(&read(&croatian, "pogledati")), [0]);
    let mut serbian = Frontend::new(Language::Serbian);
    serbian.set_user_lexicon(Some(lexicon));
    assert_eq!(stressed_syllables(&read(&serbian, "kontrola")), [1]);
    assert_eq!(stressed_syllables(&read(&serbian, "pogledati")), [1]);

    let (_, report) = UserLexicon::parse_files(&[(
        "accents_sl.json",
        r#"{"entries":[{"word":"k^ontrol*","language":"hr"},{"word":"kontróla"}]}"#,
        Some(Language::Slovenian),
    )]);
    assert_eq!((report.words, report.rejected), (1, 1));
    assert_eq!(report.first_error, "accents_sl.json: hr: an entry for another language in the file of sl");
}

/// The letter without its accent mark
fn unmarked(c: char) -> char {
    match c {
        'á' | 'à' | 'ȃ' | 'ȁ' => 'a',
        'é' | 'è' | 'ȇ' | 'ȅ' => 'e',
        'í' | 'ì' | 'ȋ' | 'ȉ' => 'i',
        'ó' | 'ò' | 'ȏ' | 'ȍ' => 'o',
        'ú' | 'ù' | 'ȗ' | 'ȕ' => 'u',
        'ŕ' | 'ȓ' | 'ȑ' => 'r',
        _ => c,
    }
}

/// The vowel that carries the stress of a word of the clause, with its tone
/// and length
fn stress_of(utterance: &Utterance, word: u16) -> Vec<(usize, Accent, bool)> {
    let vowels = word_nuclei(utterance, word);
    vowels.iter().enumerate().filter(|(_, v)| v.stressed).map(|(i, v)| (i, v.accent, v.is_long)).collect()
}

/// The words whose accent the maintainer or a tester gave or confirmed
/// (`tests/accents/confirmed.txt`; ISSUES.md I-201): no table and no rule may
/// change one of them.
#[test]
fn the_confirmed_words_keep_their_accents() {
    let confirmed = include_str!("../../../tests/accents/confirmed.txt");
    let rows: Vec<(&str, &str)> =
        confirmed.lines().filter(|row| !row.starts_with('#')).filter_map(|row| row.split_once(' ')).collect();
    assert!(rows.len() > 5000, "{} rows", rows.len());
    for language in THREE {
        let frontend = Frontend::new(language);
        let mut changed = Vec::new();
        for &(word, wanted) in &rows {
            let utterance = read(&frontend, &format!("Riječ {word}"));
            let accents: Vec<String> = stress_of(&utterance, 1)
                .iter()
                .map(|&(syllable, tone, long)| {
                    let tone = match tone {
                        F => '^',
                        R => '/',
                        _ => '\'',
                    };
                    format!("{}{tone}{}", syllable + 1, if long { ":" } else { "" })
                })
                .collect();
            if accents != [wanted] {
                changed.push(format!("{word} {wanted}: now {}", accents.join(" ")));
            }
        }
        assert!(changed.is_empty(), "{language:?}: {} changed\n{}", changed.len(), changed.join("\n"));
    }
}

/// The Croatian words of October 2026 and the tester's list of 26 November
/// in Serbian and Bosnian (the maintainer, 2026-12-23; ISSUES.md I-88): the
/// ekavian spellings, without the lengths after the accent (I-199), and the readings by
/// the clause.
#[test]
fn the_croatian_words_of_october_and_november_in_serbian_and_bosnian() {
    // The word, its stressed syllable, the tone, and its long syllables
    #[rustfmt::skip]
    let words: &[(&str, usize, Accent, &[usize])] = &[
        ("savet", 0, R, &[0]), ("saveta", 0, R, &[0]), ("nameštaj", 0, F, &[]), ("osećaj", 0, F, &[]),
        ("veština", 1, R, &[]), ("nežan", 0, F, &[0]), ("nežna", 0, R, &[0]), ("pobednik", 0, R, &[]),
        ("pobednički", 0, R, &[]), ("svetloplav", 0, R, &[0]), ("posekotina", 2, R, &[]),
        ("evropski", 0, R, &[]), ("Evropska", 0, R, &[]), ("korišćenje", 1, R, &[1]), ("delimičan", 0, F, &[]),
        ("ostareti", 0, R, &[]), ("budućnost", 1, R, &[1]), ("budućnosti", 1, R, &[1]),
        ("instrument", 1, R, &[]), ("pozicija", 1, R, &[1]), ("zarez", 0, R, &[0]), ("način", 0, R, &[0]),
        ("događaj", 0, F, &[]), ("nogomet", 0, F, &[]), ("stanovnik", 1, R, &[]), ("stanovnika", 2, R, &[2]),
        ("vatrogasaca", 1, R, &[]), ("bogatstava", 0, R, &[]),
        ("travanj", 0, F, &[0]), ("travnja", 0, F, &[0]), ("trava", 0, R, &[0]), ("lipnja", 0, F, &[0]), ("napraviti", 0, R, &[]), ("disati", 0, R, &[0]),
        ("dišem", 0, F, &[0]), ("vuče", 0, R, &[0]),
    ];
    // The clause, the word in it (from 0), and how that is read
    #[rustfmt::skip]
    let clauses: &[(&str, u16, &str)] = &[
        // the future of biti in one word, and the being
        ("Biće održano", 0, "bȉće"), ("Muzej biće otvoren", 1, "bȉće"), ("Ovo biće teško", 1, "bȉće"),
        ("Ja biću tamo", 1, "bȉću"), ("živo biće", 1, "bíće"), ("ljudsko biće", 1, "bíće"), ("biće koje misli", 0, "bíće"),
        ("prema tom biću", 2, "bíću"), ("Biće", 0, "bíće"), ("Čovjek je biće", 2, "bíće"), ("Biće je nestalo", 0, "bíće"),
        ("To je predrago biće", 3, "bíće"), ("Slatko biće u svemiru", 1, "bíće"), ("Biće čiji je smisao drugačiji", 0, "bíće"),
        ("Koliko biće", 1, "bȉće"), ("Tamo biće i hrane", 1, "bȉće"), ("Sve biće u redu", 1, "bȉće"),
        // the genitive plural and its long ending
        ("pet sati", 1, "sátī"), ("nekoliko dana", 1, "dánā"), ("godinu dana", 1, "dánā"), ("svakog dana", 1, "dȃna"),
        ("nedelju dana", 1, "dánā"), ("mnogo stvari", 1, "stvárī"),
        ("pet veština", 1, "veštínā"), ("pet anketa", 1, "ankétā"), ("bez duše", 1, "dúšē"),
        // the rising locative, with Serbian words
        ("na radu", 1, "rádu"), ("Zakon o radu", 2, "rádu"), ("prema radu", 1, "rȃdu"), ("o važnoj vesti", 2, "vésti"),
        ("na vlasti", 1, "vlásti"), ("na drugoj strani", 2, "stráni"), ("u stanu", 1, "stánu"),
        ("o tom osećaju", 2, "ȍsećāju"), ("posle pada", 1, "pȃda"),
        // nada, veseli
        ("Vlada se nada", 2, "nȃda"), ("postoji nada", 1, "náda"), ("To me veseli", 2, "vesèlī"),
        ("veseli ljudi", 0, "vȅseli"),
    ];
    for language in [Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(word, stress, tone, long) in words {
            let vowels = nuclei(&read(&frontend, word));
            let lengths: Vec<usize> = (0..vowels.len()).filter(|&i| vowels[i].is_long).collect();
            assert_eq!(stressed_syllables(&read(&frontend, word)), [stress], "{language:?} {word}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {word}");
            assert_eq!(lengths, long, "{language:?} {word}");
        }
        for &(text, word, marked) in clauses {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
    }
    // ìspuni, the verb, unless the clause shows the filling ȉspuna; in Croatian
    // too, which had read the noun after every word but the first
    #[rustfmt::skip]
    let filling: &[(&str, u16, Accent)] = &[
        ("sve da ispuni uvjete", 2, R), ("EU ispuni obećanje", 2, R), ("ako ne ispuni", 2, R),
        ("zemlje koje ispune uvjete", 2, R), ("u ispuni", 1, F), ("u zubnoj ispuni", 2, F), ("dvije ispune", 1, F),
        ("bez ispune", 1, F), ("ove ispune", 1, F),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, tone) in filling {
            assert_eq!(stress_of(&read(&frontend, text), word), [(0, tone, false)], "{language:?} {text}");
        }
    }
}

/// rȅkao, rèkla, rȅkli of reći (Školski rječnik, HJP), which the stem of réka
/// "river" had made long in Serbian; ìzrekao, òdrekao in the three languages;
/// and réci "to the river" beside the command rèci (ISSUES.md I-89).
#[test]
fn rekao_is_not_a_form_of_reka() {
    #[rustfmt::skip]
    let serbian: &[(&str, u16, &str)] = &[
        ("rekao", 0, "rȅkao"), ("Rekao", 0, "rȅkao"), ("rekla", 0, "rèkla"), ("reklo", 0, "rȅklo"), ("rekli", 0, "rȅkli"),
        ("rekle", 0, "rȅkle"), ("rekoh", 0, "rèkoh"), ("rekoše", 0, "rèkoše"), ("reče", 0, "rȅče"), ("reknem", 0, "rȅknēm"),
        ("reći", 0, "rȅći"), ("Predsednik je rekao da", 2, "rȅkao"), ("Ona mi je rekla", 3, "rèkla"),
        ("reka", 0, "réka"), ("reke", 0, "réke"), ("reku", 0, "réku"), ("rekom", 0, "rékom"), ("rekama", 0, "rékama"),
        ("rečni", 0, "rȇčni"), ("rečnog", 0, "rȇčnog"), ("rečnik", 0, "rȇčnīk"),
        ("na reci Savi", 1, "réci"), ("u velikoj reci", 2, "réci"), ("prema reci", 1, "réci"),
        ("Reci mi", 0, "rèci"), ("Molim te reci istinu", 2, "rèci"), ("reci", 0, "rèci"),
        ("rekord", 0, "rekord"), ("reklama", 0, "reklama"),
    ];
    let frontend = Frontend::new(Language::Serbian);
    for &(text, word, marked) in serbian {
        assert_eq!(stress_of(&read(&frontend, text), word), stress_of(&read(&frontend, marked), 0), "{text}");
    }
    for word in ["reka", "rekord", "reklama", "rektor"] {
        assert_eq!(nuclei(&read(&frontend, word))[0].is_long, word == "reka", "{word}");
    }
    for language in THREE {
        let frontend = Frontend::new(language);
        for word in ["rekao", "rekla", "rekli", "rekoh"] {
            assert_eq!(stressed_syllables(&read(&frontend, word)), [0], "{language:?} {word}");
            assert!(!nuclei(&read(&frontend, word))[0].is_long, "{language:?} {word}");
        }
        for word in ["izrekao", "odrekao", "porekao", "zarekao", "prorekao", "urekao", "dorekao"] {
            assert_eq!(stress_of(&read(&frontend, word), 0), [(0, R, false)], "{language:?} {word}");
        }
    }
}

/// lepéza (the maintainer, 2026-12-23), and leptir, beležiti, beleg and mlekar
/// with a short e in Serbian, where the stems of lep, beo and mleko had made
/// it long; with the words formed from them, after HJP and Školski rječnik
/// (ISSUES.md I-90).
#[test]
fn lepeza_and_the_words_that_begin_like_lep_beo_and_mleko() {
    #[rustfmt::skip]
    let words: &[(&str, usize, bool)] = &[
        ("lepeza", 1, true), ("lepeze", 1, true), ("lepezu", 1, true), ("lepezi", 1, true), ("lepezom", 1, true),
        ("lepezama", 1, true), ("Lepeza", 1, true), ("LEPEZA", 1, true),
        ("leptir", 0, false), ("leptira", 1, true), ("leptiri", 1, true), ("leptirica", 1, false),
        ("bilježiti", 0, false), ("bilježim", 0, false), ("bilježi", 0, false), ("bilježio", 0, false),
        ("bilježenje", 0, false), ("beležiti", 0, false), ("beleži", 0, false), ("beležio", 0, false),
        ("beleženje", 0, false), ("zabilježiti", 1, false), ("zabeležiti", 1, false),
        ("ljepota", 1, false), ("ljepote", 1, false), ("ljepotom", 1, false), ("lepota", 1, false),
        ("mljekarstvo", 1, true), ("mlekarstvo", 1, true), ("mljekarnica", 1, true), ("mlekarnica", 1, true),
        ("mljekara", 1, true), ("mlekara", 1, true), ("bjelutak", 1, true),
        ("lepršav", 1, false), ("lepršava", 1, false), ("lepršavo", 1, false), ("lepršavi", 1, false),
        ("lepršavog", 1, false), ("lepršavih", 1, false), ("lepršavim", 1, false), ("lepršavije", 2, false),
        ("lepršati", 1, false), ("lepršam", 1, false), ("leprša", 1, false), ("lepršaju", 1, false),
        ("lepršao", 1, false), ("lepršala", 1, false), ("zaleprša", 2, false), ("zalepršala", 2, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(word, stress, long) in words {
            assert_eq!(stress_of(&read(&frontend, word), 0), [(stress, R, long)], "{language:?} {word}");
        }
    }
    // The ekavian words that keep their long vowel, and those that are short
    let frontend = Frontend::new(Language::Serbian);
    for word in [
        "lep",
        "lepa",
        "lepo",
        "lepi",
        "lepog",
        "lepim",
        "lepiti",
        "lepio",
        "lepak",
        "lepljenje",
        "bel",
        "bela",
        "belo",
        "beli",
        "belih",
        "beliti",
        "belac",
        "belci",
        "mleko",
        "mleka",
        "mlekom",
    ] {
        let vowels = nuclei(&read(&frontend, word));
        assert!(vowels[0].stressed && vowels[0].is_long, "{word}");
    }
    for word in ["lepši", "lepet", "beleg", "beleška", "beležnica", "belica", "mlekar", "mlekarski", "Belgija"] {
        let vowels = nuclei(&read(&frontend, word));
        assert!(vowels[0].stressed && !vowels[0].is_long, "{word}");
    }
}

/// The Croatian tester's lists of 8 to 17 December 2026 in Serbian and
/// Bosnian (the maintainer, 2026-12-23; ISSUES.md I-87): the ekavian
/// spellings, without the lengths after the accent (I-199), and the readings by
/// the clause with these languages' words.
#[test]
fn the_testers_lists_of_december_in_serbian_and_bosnian() {
    // The word, its stressed syllable, the tone, and its long syllables
    #[rustfmt::skip]
    let words: &[(&str, usize, Accent, &[usize])] = &[
        ("vernik", 0, F, &[0]), ("vernici", 0, F, &[0]), ("zamenu", 0, F, &[0]), ("savest", 0, R, &[0]),
        ("rečnik", 0, F, &[0]), ("rečnicima", 0, F, &[0]), ("primer", 0, R, &[0]), ("primerak", 0, R, &[0]), ("primerka", 0, R, &[0]),
        ("primeraka", 0, R, &[0]), ("verodostojan", 2, R, &[]), ("pevačica", 1, R, &[]),
        ("menjačnica", 1, R, &[]), ("pridev", 0, R, &[0]), ("provera", 0, F, &[]), ("proverim", 0, R, &[]),
        ("osvežiti", 0, R, &[]), ("vetrovit", 1, R, &[]), ("povetarac", 2, R, &[2]), ("slepoća", 1, R, &[]),
        ("svetlina", 1, R, &[]), ("podsetiti", 0, R, &[]), ("podrazumeva", 2, R, &[]),
        ("podrazumevaju", 3, R, &[3]), ("delimično", 0, F, &[]), ("jevanđelje", 1, R, &[]),
        ("direktorijum", 2, R, &[2]), ("zabrana", 0, F, &[0]), ("sudbina", 0, F, &[]), ("započeti", 1, R, &[]),
        ("započet", 0, F, &[]), ("muškarac", 1, R, &[1]), ("muškaraca", 1, R, &[1]),
        ("zec", 0, F, &[0]), ("zečevi", 0, F, &[]), ("naslov", 0, R, &[0]), ("stranaka", 0, F, &[0]),
        ("političar", 1, R, &[]), ("dodataka", 1, R, &[1]), ("zvučnik", 0, F, &[0]),
        ("smetaju", 0, R, &[0]), ("pokušavaju", 2, R, &[2]),
    ];
    // The clause, the word in it (from 0), and how that is read
    #[rustfmt::skip]
    let clauses: &[(&str, u16, &str)] = &[
        // the third person and the command
        ("Neko uključi svetlo", 1, "ùključi"), ("Niko ne završi posao", 2, "zàvrši"), ("Uključi svetlo", 0, "ukljúči"),
        ("Rat završi za godinu dana", 1, "zàvrši"), ("Najpre završi prijavu", 1, "zavŕši"), ("Ona proveri poštu", 1, "pròveri"),
        ("U proveri je utvrđeno", 1, "prȍveri"),
        // boja and pojava by "se"
        ("Ko se boji mraka", 2, "bòji"), ("Menjaju se boje", 2, "bóje"), ("kad se na ekranu pojave poruke", 4, "pòjave"),
        ("Dve boje", 1, "bóje"),
        // the genitive of poziv, nastup, pristup, and the verbs
        ("posle poziva", 1, "póziva"), ("pre nastupa", 1, "nástupa"), ("tokom nastupa", 1, "nástupa"),
        ("Ko pristupa podacima", 1, "prìstupa"), ("Vlada poziva građane", 1, "pòziva"), ("spisak poziva", 1, "póziva"),
        // vremena, imena, prava
        ("lepa vremena", 1, "vremèna"), ("Nemam vremena", 1, "vrȅmena"), ("poslednja vremena", 1, "vremèna"),
        ("pravo mesto", 0, "prȃvo"), ("prava reč", 0, "prȃva"), ("u pravo vreme", 1, "prȃvo"), ("ljudska prava", 1, "práva"),
        // the rising locative, the preposition niz, the name
        ("u gradu", 1, "grádu"), ("po velikom gradu", 2, "grádu"), ("prema gradu", 1, "grȃdu"), ("niz reči", 0, "nȋz"),
        ("Crna Gora", 0, "cȓna"), ("On me uvek napada", 3, "nàpada"),
        // "da" and "ne" have the verb after them
        ("umesto da napada vladu", 2, "nàpada"), ("Niko ga ne prekida", 3, "prèkida"), ("mora da pregleda poštu", 2, "prègleda"),
        ("Rekli su da napada nije bilo", 3, "nápada"), ("posle napada", 1, "nápada"), ("prekid pregleda", 1, "prégleda"),
    ];
    for language in [Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(word, stress, tone, long) in words {
            let vowels = nuclei(&read(&frontend, word));
            let lengths: Vec<usize> = (0..vowels.len()).filter(|&i| vowels[i].is_long).collect();
            assert_eq!(stressed_syllables(&read(&frontend, word)), [stress], "{language:?} {word}");
            assert_eq!(vowels[stress].accent, tone, "{language:?} {word}");
            assert_eq!(lengths, long, "{language:?} {word}");
        }
        for &(text, word, marked) in clauses {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
        // rȃdi, whose accent does not move to "ne" (I-199), and the command Ne rádi to!
        assert_eq!(stress_of(&read(&frontend, "Ne radi to"), 1), [(0, F, true)], "{language:?}");
        let command = frontend.process(&chars("Ne radi to"), Punctuation::Exclamation, false);
        assert_eq!(stress_of(&command, 1), [(0, R, true)], "{language:?}");
        // The preposition leans on its noun and is short
        assert!(!word_nuclei(&read(&frontend, "Niz merdevine"), 0)[0].is_long, "{language:?}");
    }
}

/// The Croatian tester's list of 2026-12-15 (ISSUES.md I-58): the syllable
/// and the length as the tester marked them, the tone as HJP and Školski
/// rječnik have it, in the forms of each word; and the names. Serbian and
/// Bosnian since I-87.
#[test]
fn a_croatian_testers_accents_of_2026_12_15() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "Bóji", "Dívić", "Fáruk", "Fáruka", "Káta", "Kìnez", "Kinéza", "Kinézi", "Kítić", "Kítića", "Kòliko",
        "Mȃrko", "Márković", "Márkovića", "Mȋrka", "Mȋrko", "Nȋz", "Tȏma", "Vínković", "Vláda", "Zȃbrana",
        "Zdrávković", "Zdrávkovića", "algorìtam", "algorìtamski", "algorìtma", "algorìtmi", "bója", "bójama", "bóje",
        "bóji", "bójom", "bóju", "cìtat", "citáti", "dàljinski", "dàljinskog", "definícija", "definícijama",
        "definícije", "defìnisati", "defìnišem", "direktórij", "direktórija", "direktóriji", "direktórijima",
        "dívić", "djȅlimično", "dobrodòšlica", "dobrodòšlice", "dodátaka", "dokumènata", "dokumènta", "dokumènti",
        "dokumèntima", "dokumèntu", "eksponènti", "elemènata", "elemènta", "elemènti", "fáruk", "fókus",
        "funkcionálnost", "glúha", "gluhoslijépe", "glúpa", "gnjȃvim", "iskljúči", "ìspravljanja", "ìstaknem",
        "istàkni", "ìstaknut", "ìstaknuta", "ìstaknuto", "ìsticanje", "ívkić", "izgòvaraj", "izgovòri", "ìzgrađen",
        "ìzgrađena", "ìzgrađeno", "jȃko", "jȃvlja", "jȃvljaj", "jávljaju", "jȃvljam", "jávljanja", "jávljanje",
        "jávljati", "jednàdžba", "kandìdat", "kandidáti", "katastrófa", "kìnez", "kinézu", "kítić", "kòliko",
        "konkrètnih", "kontròlira", "koordináte", "lȃžan", "lážna", "lȃžni", "lȃžnih", "lȃžno", "lȃžnom", "lìvada",
        "logarìtam", "logarìtma", "mȃlj", "málja", "máljevi", "márković", "milisekúndama", "mȋrko", "mȏg", "mȏga",
        "mȏm", "mȏme", "nàdzirati", "napísati", "nàpiše", "nàpišem", "nàpišeš", "nápredan", "nápredna", "náprednih",
        "nápredno", "náredbene", "nástup", "nástupa", "nàstupam", "nastúpati", "nástupe", "nástupima", "nastúpiti",
        "nenáredbenim", "nȅpravilan", "nȅsebičan", "nȋz", "nízova", "nízovi", "nȋzu", "oblíka", "oblikovánje",
        "òstala", "òstale", "òstali", "òstalih", "òstalo", "òstalog", "òsvježeno", "òsvježi", "òsvježim",
        "performànse", "pláća", "pláćaju", "plȃćam", "pláćama", "plȃćamo", "pláćao", "pláćati", "pláće", "pláći",
        "pláćom", "pláću", "plȃn", "plȃna", "plȃnom", "plȁnova", "plȁnovi", "plȃnu", "podrazùmijeva",
        "podrazumijévaju", "podrazùmijevani", "podrazùmijevano", "podrazùmjevano", "pódručja", "pódručje",
        "pódručjima", "pogòtovo", "pòkupi", "pòkupila", "pòkupili", "pòkupim", "pòkupio", "pòkupiti", "pòkupljen",
        "pònaša", "pònašaj", "ponášaju", "pònašam", "ponášanje", "ponášao", "ponášati", "pònavlja", "pònavljaj",
        "pònavljam", "ponávljanje", "pònavljaš", "ponávljati", "porádi", "pòradim", "porádio", "poráditi",
        "poravnánja", "poravnánje", "porinúće", "poslùžitelj", "poteškòće", "pòzdravlja", "pòzdravljam",
        "pòzdravljanje", "pòzdravljati", "póziv", "póziva", "pózivi", "pózivima", "prèčac", "prečàca", "prečàci",
        "prečàcima", "prégled", "prégleda", "prégledi", "préglednici", "préglednik", "préglednika", "prékid",
        "prékida", "prékidom", "prézime", "prézimena", "prézimenima", "prézimenom", "prézimenu", "prilagòditi",
        "prilàgođen", "prilàgođenog", "prȋma", "prímaju", "prȋmam", "prímanja", "prímanje", "prímao", "prímati",
        "príručnik", "prístup", "pristúpati", "pristúpiti", "prȏći", "prodavaònica", "prȏđem", "pròfil", "profíla",
        "profíli", "profílima", "profílu", "próđi", "pròmil", "promíla", "promílom", "próred", "prȍvjera",
        "prȍvjere", "pròvjeren", "pròvjeri", "pròvjerim", "pròvjerio", "pròvjerite", "pròvjeriti", "pȗt", "púta",
        "pútem", "pútevi", "pútovi", "pútu", "račùnar", "računára", "računáre", "računári", "rȃsprava",
        "razlùčivost", "ràzmišlja", "razmíšljaju", "ràzmišljam", "razmíšljanje", "razmíšljao", "razmíšljati",
        "rȕkovanja", "rȕkovanje", "rȕkovao", "rȕkovati", "rȗkuje", "rȗkujem", "simbóla", "slabovídnost", "sljepòća",
        "sȕdbina", "sȕdbine", "sȕdbinski", "svjetlìna", "svȏg", "svȏga", "svójstva", "svȏm", "svȏme", "tàlenat",
        "tàlenata", "tàlent", "tàlenta", "tàlenti", "tícati", "tȋče", "tȋču", "tipkóvnički", "tipkóvničkim", "tvȏg",
        "tvȏga", "tvȏm", "tvórnica", "tvórničke", "ukljúči", "únos", "únosa", "únosom", "ùnutar", "ùpisan",
        "ùpisani", "ùpisanih", "uporédi", "upòredim", "upòredimo", "uporédio", "uporédite", "uporéditi",
        "upràvitelj", "upràvitelja", "uređìvačke", "uređìvački", "ùsvaja", "ùsvajam", "ùsvajamo", "usvájanje",
        "usvájati", "uvláčenje", "ùvlačim", "uvláčiti", "vínković", "vláda", "vládaju", "vlȃdam", "vládao",
        "vládati", "vláde", "vládi", "vládu", "zȃbrana", "zȃbrane", "zȃbranu", "záglavlja", "zápis", "zápisa",
        "zápisi", "zápisnik", "zdrávković", "zemálja",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).collect();
            // The small diviću and kitiću are futures there (I will marvel,
            // adorn), so that divić and kitić are not only names
            if language != Language::Croatian && ["divić", "kitić"].contains(&&plain[..]) {
                continue;
            }
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{language:?} {marked}");
            // A name spelled like a common word needs its capital
            for text in [plain.clone(), plain.to_uppercase()] {
                if plain.starts_with(char::is_uppercase) && text != plain {
                    continue;
                }
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?} {text}");
            }
        }
        // The tester's second mark in upisanih, the long i of HJP's ùpīsān
        let vowels = nuclei(&read(&frontend, "upisanih"));
        assert!(vowels[0].stressed && !vowels[0].is_long && vowels[1].is_long);

        // The bare dokument and eksponent like their other forms, and element on
        // the first syllable beside elemènti (the maintainer, 2026-12-15)
        for (word, stressed) in [("dokument", 2), ("Novi dokument", 4), ("eksponent", 2), ("element", 0)] {
            assert_eq!(stressed_syllables(&read(&frontend, word)).last(), Some(&stressed), "{language:?} {word}");
        }
        // Left as they were: the bare oblik beside oblíka, nouns and verbs spelled or derived
        // like the list's, and toliko and ukoliko, a question for the tester
        for word in ["oblik", "obliku", "oblikom", "toliko", "ukoliko", "bojati", "pojava"] {
            let vowels = nuclei(&read(&frontend, word));
            assert!(vowels.iter().all(|vowel| !vowel.is_long), "{language:?} {word}");
        }
    }
}

/// What the clause decides in the tester's list of 2026-12-15 (ISSUES.md
/// I-58): pojave and boje by their "se", uključi and isključi the command
/// unless the clause shows the third person, niz the noun or the
/// preposition, and the names that need a capital.
#[test]
fn croatian_readings_by_context_of_2026_12_15() {
    // The clause, the word in it (from 0), and how that is read
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        // pojaviti se, bojati se by their "se"; the nouns pojava, boja
        ("Na zaslonu se pojave poruke", 3, "pòjave"), ("Pojave se greške", 0, "pòjave"),
        ("kad se na zaslonu pojavi", 4, "pòjavi"),
        ("plava boja", 1, "bója"), ("u boji", 1, "bóji"), ("bijele boje", 1, "bóje"),
        ("Pojavi se", 0, "pojávi"), ("Boji se mraka", 0, "bòji"), ("Boji li se mraka", 0, "bòji"), ("Čega se ljudi boje", 3, "bòje"),
        // the command, alone and after a noun, and the third person
        ("Uključi zvuk", 0, "ukljúči"), ("Tipka uključi", 1, "ukljúči"), ("Klikni i isključi", 2, "iskljúči"),
        ("Molim te uključi zvuk", 2, "ukljúči"),
        ("On uključi svjetlo", 1, "ùključi"), ("da se uključi", 2, "ùključi"), ("kad netko uključi svjetlo", 2, "ùključi"),
        ("ali se ponekad uključi u raspravu", 3, "ùključi"), ("On samo isključi zvuk", 2, "ìsključi"),
        // plán and níz after a locative preposition; the preposition niz
        ("u planu", 1, "plánu"), ("u nizu", 1, "nízu"), ("niz podataka", 0, "nȋz"),
        // oblíka in the singular too, plaća the noun and the verb
        ("ovog oblika", 1, "oblíka"), ("mala plaća", 1, "pláća"), ("On plaća račun", 1, "pláća"),
        // the genitives nástupa, póziva, prístupa, and the verbs spelled so
        ("nastupa", 0, "nástupa"), ("poziva", 0, "póziva"), ("pet poziva", 1, "póziva"), ("broj poziva", 1, "póziva"),
        ("od posljednjeg nastupa", 2, "nástupa"), ("nema pristupa", 1, "prístupa"), ("Pregled poziva", 1, "póziva"),
        ("dva propuštena poziva", 2, "póziva"), ("Zabrana pristupa", 1, "prístupa"),
        ("On nastupa u Zagrebu", 1, "nàstupa"), ("Često nastupa", 1, "nàstupa"), ("Nastupa na festivalima", 0, "nàstupa"),
        ("Marko poziva", 1, "pòziva"), ("koji se poziva na zakon", 2, "pòziva"), ("tko pristupa", 1, "prìstupa"),
        ("On pregleda poštu", 1, "prègleda"), ("On prekida vezu", 1, "prèkida"), ("prekida veze", 0, "prékida"),
        // The sentences of the review of 2026-12-15: what surrounds them
        // calls for the genitive, or only looks so
        ("prilikom nastupa", 1, "nástupa"), ("vratio se s nastupa", 3, "nástupa"),
        ("nakon njihova nastupa", 2, "nástupa"), ("kvaliteta nastupa", 1, "nástupa"),
        ("za vrijeme nastupa", 2, "nástupa"), ("Koliko poziva imam", 1, "póziva"),
        ("obavijesti poruka i poziva", 3, "póziva"), ("On ih poziva", 2, "pòziva"), ("Njega poziva", 1, "pòziva"),
        ("Dva puta nastupa u Zagrebu", 2, "nàstupa"), ("Drugi dan nastupa Oliver", 2, "nàstupa"),
        ("gost nastupa večeras", 1, "nàstupa"), ("Nakon toga nastupa Gibonni", 2, "nàstupa"),
        ("psiholog poziva na oprez", 1, "pòziva"), ("Sanja nastupa večeras", 1, "nàstupa"),
        // "se" a few words before uključi, a label's adverb, a command joined
        ("Računalo se iznenada isključi", 3, "ìsključi"), ("Zaslon se nakon minute isključi", 4, "ìsključi"),
        ("Automatski uključi titlove", 1, "ukljúči"), ("Računalo automatski uključi zvuk", 2, "ùključi"),
        ("U postavkama pronađi Bluetooth i uključi ga", 5, "ukljúči"), ("Javi se i uključi zvuk", 3, "ukljúči"),
        // the "se" of another verb beside pojave and boje
        ("kad se pojave titlovi", 2, "pòjave"), ("dok se ne pojavi", 3, "pòjavi"), ("Na uređaju se pojave obavijesti", 3, "pòjave"),
        ("Prikazuju se boje", 2, "bóje"), ("Što se tiče boje", 3, "bóje"), ("Boje se invertiraju", 0, "bóje"),
        ("Boje se mraka", 0, "bòje"),
        // the prepositions niz and poradi, the noun u provjeri
        ("niz podataka", 0, "nȋz"), ("poradi toga", 0, "pȍradi"), ("Poradi na tome", 0, "porádi"),
        ("poradi", 0, "porádi"), ("u provjeri", 1, "prȍvjeri"), ("Provjeri", 0, "Pròvjeri"),
        // the names, also opening a sentence; tom stays, and kat is long and
        // falling since the maintainer's queue of 2026-12-23 (I-86)
        ("Katu treba popravak", 0, "kȃtu"), ("na drugom katu", 2, "kátu"),
        ("Marko je došao", 0, "Mȃrko"), ("Vidim Marka", 1, "Mȃrka"), ("Kata je tu", 0, "Káta"),
        ("Toma je tu", 0, "Tȏma"), ("Vidim Katu", 1, "Kátu"),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
        for (text, word) in [
            ("prirodne pojave", 1),
            ("nova pojava", 1),
            ("Marka je skupa", 0),
            ("prvog toma", 1),
            ("Tome se nadam", 0),
            ("Tomu je tako", 0),
            ("Što se tiče pojave virusa", 3),
            ("Takve se pojave događaju", 2),
            ("Opisuju se pojave", 2),
            ("Pojave se dijele na dvije skupine", 0),
        ] {
            let stress = stress_of(&read(&frontend, text), word);
            assert!(matches!(stress[..], [(0, _, false)]), "{language:?} {text}: {stress:?}");
        }
        // An English by is the unstressed bi, as before
        assert!(stress_of(&read(&frontend, "Made by Laprdus"), 1).is_empty());
        // The preposition leans on its noun
        let stairs = read(&frontend, "Niz stepenice");
        assert!(!word_nuclei(&stairs, 0)[0].is_long);
        assert!(word_nuclei(&read(&frontend, "Niz podataka"), 0)[0].is_long);
    }
}

/// The Croatian tester's sixth list, of 2026-12-17 (ISSUES.md I-76): the
/// syllable and the length as the tester marked them, the tone as HJP and
/// Školski rječnik have it, in the forms of each word. Serbian and Bosnian
/// since I-87.
#[test]
fn a_croatian_testers_accents_of_2026_12_17() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "arhìtekata", "àspekata", "cȓn", "cŕna", "cȓne", "cȓni", "cȓnih", "cȓno", "cȓnog", "cȓnoj", "cȓnom", "cȓnu",
        "dȃje", "dȃjem", "dȃjemo", "dȃjete", "dȃješ", "dȃju", "dávala", "dávao", "dávati", "dèfekata", "dijàlekata",
        "dòvršen", "dòvršena", "dòvršeno", "dòvršenog", "dovŕšila", "dòvršim", "dovŕšio", "dovŕšiti", "dòvršiš",
        "dváput", "èfekata", "ìnsekata", "intèlekata", "ìzdrže", "izgòvara", "izgòvaraj", "izgováraju", "izgòvaram",
        "izgòvaramo", "izgovárao", "izgovárati", "izgòvaraš", "ìzvršen", "ìzvršim", "izvŕšiti", "jedànput",
        "kònflikata", "kréni", "krétanja", "krétanje", "krȕh", "krùmpir", "krumpíra", "krumpíre", "krumpíri",
        "krumpírom", "krumpíru", "kȓv", "kùhača", "kùhače", "kùhačom", "kùhaču", "kvȃr", "kvȃra", "kváran", "kvȃre",
        "kvȃri", "kvȃrim", "kvário", "kváriti", "kvȃriš", "kvárna", "kvȃrni", "kvȃrno", "kvȃrnog", "lìmun", "lìmuna",
        "lìmuni", "lìmunom", "lìmunu", "mȇsa", "mȇso", "mȇsom", "mȇsu", "motòrici", "motòrika", "motòrike",
        "motòrikom", "motòriku", "národna", "národne", "národni", "národnih", "národno", "národnog", "národnom",
        "návod", "návoda", "nàvodim", "návodima", "nàvodimo", "navòdio", "navòditi", "nàvodiš", "návodu", "nàvođenje",
        "nìvo", "nivòa", "nivòi", "nivòom", "nivòu", "nȏž", "nóža", "nóžem", "nóževa", "nóževi", "nóžu", "òbnovim",
        "òbnovljen", "òdrže", "òdržim", "okrétanje", "òtvoren", "òtvorena", "òtvoreno", "òtvorim", "òtvorimo",
        "otvòrio", "otvòriti", "òtvoriš", "palàčinaka", "palačínka", "palačínkama", "palačínke", "palačínku",
        "plàfon", "plafóna", "plafónom", "plafónu", "plȃv", "pláva", "plȃve", "plȃvi", "plȃvih", "plȃvim", "plȃvo",
        "plȃvog", "plȃvoj", "plȃvom", "plȃvu", "pláža", "plážama", "pláže", "pláži", "plážom", "plážu", "pódne",
        "pódneva", "pódnevu", "pòdrže", "pojačánja", "pojačánje", "pokréni", "pokrétanja", "pokrétanje", "pokrétanju",
        "pòkvaren", "pòkvarim", "pokváriti", "pònovim", "ponòvio", "ponòviti", "pònoviš", "pònovljen", "pònovljena",
        "pònovljenih", "pòpravi", "pòpravila", "pòpravili", "pòpravim", "pòpravio", "pòpraviti", "pòpravlja",
        "pòpravljam", "pòpravljati", "pòpravljen", "poravnánje", "pòsadim", "posáditi", "pòsađen", "pótez", "póteza",
        "póteze", "pótezi", "pótezom", "pótezu", "pòtvrdim", "potvŕdio", "potvŕditi", "pòtvrdiš", "pòtvrđen",
        "pòtvrđena", "pòtvrđeno", "povjetárac", "povjètaraca", "povjetárca", "povjetárcem", "povjetárci",
        "povjetárcu", "preskákala", "preskákao", "preskákati", "prèskače", "prèskačem", "prèskačeš", "prèskaču",
        "préthodan", "préthodna", "préthodni", "préthodnih", "préthodno", "préthodnog", "préthodnoj", "préthodnom",
        "préthodnu", "prèvodim", "prevòdio", "prevòditi", "prèvodiš", "prèvođenja", "prèvođenje", "prìdrže", "príkaz",
        "príkaza", "príkaze", "príkazi", "príkazom", "príkazu", "prózor", "prózora", "prózore", "prózori",
        "prózorima", "prózorom", "prózoru", "prȗža", "prúžaju", "prȗžam", "prȗžamo", "prúžao", "prúžati", "prȗžaš",
        "rȃde", "rȃdi", "rádila", "rȃdim", "rȃdimo", "rádio", "ráditi", "rȃdiš", "rȃdna", "rȃdne", "rȃdni", "rȃdnih",
        "rȃdnim", "rȃdno", "rȃdnog", "rȃdnoj", "rȃdnom", "rȃdnu", "rávan", "rávna", "rȃvne", "rȃvni", "rȃvnih",
        "rȃvno", "rȃvnog", "rȃvnoj", "rȃvnom", "rȃvnu", "razìna", "razìnama", "razìne", "razìni", "razìnom", "razìnu",
        "rázvoj", "rázvoja", "rázvojna", "rázvojne", "rázvojni", "rázvojnog", "rázvojnom", "róza", "sȃde", "sȃdi",
        "sádila", "sȃdim", "sȃdimo", "sádio", "sáditi", "sȃdiš", "sàdrže", "sàdrži", "sàdržim", "saláta", "saláte",
        "salátu", "sistéma", "sistéme", "sistémi", "sistémima", "sistémom", "sistému", "skákala", "skákao", "skákati",
        "skȃče", "skȃčem", "skȃčeš", "skȃču", "skrétanje", "skrétati", "skrȇće", "skrȇćem", "slȃn", "slána", "slȃni",
        "slȃno", "slȃnog", "smanjénja", "smanjénje", "smanjénju", "smȇđ", "smȇđa", "smȇđe", "smȇđeg", "smȇđem",
        "smȇđi", "smȇđih", "smȇđim", "smȇđoj", "smȇđu", "stȃvka", "stȃvke", "stȃvku", "súnčan", "súnčana", "súnčani",
        "súnčano", "súnčanog", "táblica", "táblicama", "táblice", "táblici", "táblicom", "táblicu", "tríput",
        "ùtvrdim", "utvŕditi", "ùtvrđeno", "vjetròvit", "vjetròvita", "vjetròviti", "vjetròvito", "vjetròvitog",
        "vòda", "vòde", "vráta", "vrátima", "zàdržan", "zàdržana", "zadr̀žava", "zadr̀žavam", "zadržávati", "zàdrže",
        "zàdržim", "zàdržimo", "zàdržiš", "zàtvoreno", "zàtvorim", "zatvòriti", "zàtvoriš", "zȃštita", "zȃštite",
        "zaštítio", "zaštítiti", "záštitni", "záštitnik", "záštitnika", "záštitnog", "zȃštitom", "zȃštitu", "zȋd",
        "zȋda", "zȋdom", "zȋdu", "zlȃta", "zlátna", "zlȃtne", "zlȃtni", "zlȃtnih", "zlȃtno", "zlȃtnog", "zlȃtnoj",
        "zlȃtnom", "zlȃtnu", "zlȃto", "zvȗčnici", "zvȗčnicima", "zvȗčnik", "zvȗčnika", "zvȗčnike", "zvȗčnikom",
        "zvȗčniku", "žȇnka", "žȇnkama", "žȇnke", "žȇnki", "žȇnkom", "žȇnku", "žȋv", "žíva", "žíve", "žívi", "žȋvih",
        "žívim", "žȋvo", "žȋvog", "žȋvom", "žȗt", "žúta", "žȗte", "žȗti", "žȗtih", "žȗto", "žȗtog", "žȗtoj", "žȗtom",
        "žȗtu",
    ];
    // Words the list marks as they were read already, and the short forms
    // beside the long ones (kȑvi beside kȓv, zȉdovi, kvȁrovi, dȁti beside
    // dȃjem): the syllable and the length, whatever the tone. The bare
    // zlatan, also the name Zlatan, is as it was
    #[rustfmt::skip]
    const AS_BEFORE: &[(&str, usize, bool)] = &[
        ("crvena", 0, false), ("crvene", 0, false), ("crvenu", 0, false), ("dala", 0, false), ("dali", 0, false),
        ("dao", 0, false), ("dati", 0, false), ("krevet", 0, false), ("kreveta", 0, false), ("kruha", 0, false),
        ("krvav", 0, false), ("krvava", 0, false), ("krvi", 0, false), ("krvlju", 0, false), ("kuhano", 0, false),
        ("kvarovi", 0, false), ("ljubičast", 0, false), ("ljubičasta", 0, false), ("ljubičastog", 0, false),
        ("mlijeka", 0, true), ("mlijeko", 0, true), ("otvoriti", 1, false), ("pečeno", 0, false),
        ("pojačanje", 2, true), ("popravak", 0, false), ("popravni", 0, false), ("poravnanje", 2, true),
        ("pružim", 0, false), ("pružiti", 0, false), ("sistem", 0, false), ("sustav", 0, true), ("sustava", 0, true),
        ("vilica", 0, false), ("vilice", 0, false), ("vrijednost", 0, true), ("vrijednosti", 0, true),
        ("zadržati", 1, false), ("zaštititi", 1, true), ("zelena", 0, false), ("zelene", 0, false),
        ("zelenu", 0, false), ("zidovi", 0, false), ("zlatan", 0, false), ("čaša", 0, false), ("čaše", 0, false),
        ("šalica", 0, false), ("šalice", 0, false), ("žlica", 0, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).filter(|&c| c != '\u{300}').collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{language:?} {marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?} {text}");
            }
        }
        for &(word, syllable, long) in AS_BEFORE {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {word}: {stress:?}"
            );
        }
    }
}

/// What the clause decides in the tester's list of 2026-12-17 (ISSUES.md
/// I-76): navodi and navode are the verb unless the clause shows the noun
/// (the maintainer's decision), and the verbs of the list keep their
/// commands beside the presents that moved to the first syllable.
#[test]
fn croatian_readings_by_context_of_2026_12_17() {
    // The clause, the word in it (from 0), and how that is read
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        // the verb, also where a word before it only looks like one that agrees
        ("On navodi primjer", 1, "nàvodi"), ("Kako navodi izvor", 1, "nàvodi"), ("Navodi se da je kriv", 0, "nàvodi"),
        ("U izvješću se navodi smrtna kazna", 3, "nàvodi"), ("Autor navodi tri razloga", 1, "nàvodi"),
        ("Toni navodi primjer", 1, "nàvodi"), ("Marko koji navodi primjer", 2, "nàvodi"),
        ("On često navodi isti primjer", 2, "nàvodi"), ("U tužbi navodi da nije kriv", 2, "nàvodi"),
        ("U prošloj godini navodi tri slučaja", 3, "nàvodi"), ("Izvor blizak vlasti navodi drugo", 3, "nàvodi"),
        ("Isti navodi kako nije bio tamo", 1, "nàvodi"), ("Prvi navodi jedno a drugi navodi drugo", 1, "nàvodi"),
        ("Prvi navodi jedno a drugi navodi drugo", 5, "nàvodi"), ("Da navodi izvore", 1, "nàvodi"),
        ("Ne navodi izvor", 1, "nàvodi"), ("Ministarstvo navodi iz kojih razloga", 1, "nàvodi"),
        ("Marulić navodi iz Petrarke", 1, "nàvodi"),
        // the noun: a word that agrees before it, su, nisu, će after it, at the
        // head before iz or o, alone
        ("Navodi iz članka nisu točni", 0, "návodi"), ("Ti navodi nisu točni", 1, "návodi"),
        ("Navodi o korupciji", 0, "návodi"), ("Medijski navodi su lažni", 1, "návodi"),
        ("Njegovi navodi nisu potvrđeni", 1, "návodi"), ("Tvrdi da navodi nisu točni", 2, "návodi"),
        ("Takvi navodi štete svima", 1, "návodi"), ("Navodi optužnice su neutemeljeni", 0, "návodi"),
        ("Svi navodi bit će provjereni", 1, "návodi"), ("Navodi će biti provjereni", 0, "návodi"),
        ("Novinski navodi govore drugo", 1, "návodi"),
        // navode the verb: "te" the conjunction, a country in -ske, alone
        ("Mediji navode da je kriv", 1, "nàvode"), ("Novine navode drugo", 1, "nàvode"),
        ("Kako navode iz policije", 1, "nàvode"), ("Iz Hrvatske navode da nema problema", 2, "nàvode"),
        ("Vlasti Republike Srpske navode drugo", 3, "nàvode"), ("One navode da nisu znale", 1, "nàvode"),
        ("Policija je izvijestila te navode kako nema ozlijeđenih", 4, "nàvode"),
        ("Izvori navode kako nije bilo žrtava", 1, "nàvode"), ("Navode kako je sve u redu", 0, "nàvode"),
        ("Provjerene informacije navode drugo", 2, "nàvode"), ("Stručnjaci često navode ovaj primjer", 2, "nàvode"),
        ("Potvrdili su da novine navode drugo", 4, "nàvode"), ("Navode", 0, "nàvode"), ("Oni to navode", 2, "nàvode"),
        // navode the noun: the object of a verb of claims, after a preposition,
        // after a word that agrees, before whose they are
        ("Odbacio je navode", 2, "návode"), ("Demantirao je te navode", 3, "návode"),
        ("Odbacila je sve te navode", 4, "návode"), ("Beqaj je negirao navode optužbe kao lažne", 3, "návode"),
        ("Potvrdio navode optužnice", 1, "návode"), ("Vezan uz navode s početka", 2, "návode"),
        ("Njegove navode nitko nije potvrdio", 1, "návode"), ("Osvrnuo se na navode iz članka", 3, "návode"),
        ("Ne želi komentirati medijske navode", 4, "návode"), ("Policija provjerava navode", 2, "návode"),
        ("Lažne navode šire svi", 1, "návode"),
        // The review of the round. The verb: after a surname or an adverb in
        // -ski, the pronoun ti, before what is listed or asked, alone after
        // a quotation, after a noun or an adverb that begins like a verb of
        // claims
        ("Zelenski navodi kako je napad odbijen", 1, "nàvodi"), ("Sustav automatski navodi izvor", 2, "nàvodi"),
        ("On ti navodi primjer", 2, "nàvodi"), ("Policija navodi prijave građana", 1, "nàvodi"),
        ("Obrana navodi svjedoka koji je sve vidio", 1, "nàvodi"), ("Navodi iz kojeg je grada", 0, "nàvodi"),
        ("Navodi o čemu se radi", 0, "nàvodi"), ("Navodi", 0, "nàvodi"),
        ("Istraživači navode da je cjepivo sigurno", 1, "nàvode"),
        ("Mediji ponovno navode kako je ministar podnio ostavku", 2, "nàvode"),
        ("Kao iznos navode pet milijuna kuna", 2, "nàvode"), ("Nakon provjere navode da je sve u redu", 2, "nàvode"),
        ("Kasnije navode kako su pogriješili", 1, "nàvode"),
        ("Tužitelji navode optužnice iz ranijih postupaka", 1, "nàvode"),
        // ... and the noun: su, jesu, postoje before it, whose they are and
        // what they are about, the verb of claims after it, an auxiliary
        // before navode
        ("Ti su navodi netočni", 2, "návodi"), ("Ako su navodi točni", 2, "návodi"),
        ("Jesu li navodi točni", 2, "návodi"), ("Postoje navodi da je novac nestao", 1, "návodi"),
        ("Pojavili su se navodi o namještanju utakmica", 3, "návodi"), ("Ovo su samo navodi", 3, "návodi"),
        ("Ruski navodi o napadu nisu potvrđeni", 1, "návodi"),
        ("Teški navodi protiv ministra potresli su vladu", 1, "návodi"),
        ("Navodi koji su se pojavili u medijima nisu točni", 0, "návodi"),
        ("Te navode odbacio je ministar", 1, "návode"), ("Navode o korupciji odbacio je i premijer", 0, "návode"),
        ("Navode je demantirao i sam ministar", 0, "návode"), ("Policija ispituje navode o zlostavljanju", 2, "návode"),
        ("Tužba sadrži navode o prijevari", 2, "návode"), ("Ministar je navode nazvao lažima", 2, "návode"),
        ("Sud je razmotrio navode žalbe", 3, "návode"), ("Provjerit ćemo navode", 2, "návode"),
        // Cȓnā Gòra beside cŕna, the locatives of Školski rječnik
        ("Crna Gora je lijepa zemlja", 0, "cȓna"), ("Ravna Gora", 0, "rȃvna"), ("Stroj je u kvaru", 3, "kváru"),
        ("Slika je na zidu", 3, "zídu"),
        // other words of the list inside a clause
        ("Radi dobro", 0, "rȃdi"), ("Ne radi", 1, "rȃdi"), ("Zid od cigle", 0, "zȋd"), ("crna boja", 0, "cŕna"),
        ("u podne", 1, "pódne"), ("ispred vrata", 1, "vráta"), ("zlatna medalja", 0, "zlátna"),
        ("o zaštiti okoliša", 1, "zȃštiti"),
    ];
    // The clause, the word in it, its stressed syllable and whether that is
    // long: the commands keep the syllable before the ending, after a
    // gesture's adverb too; the present and the passive are on the first
    // syllable (the second in izgòvara)
    #[rustfmt::skip]
    let places: &[(&str, u16, usize, bool)] = &[
        ("Dodirni i zadrži", 2, 1, false), ("Dvaput dodirni i zadrži", 3, 1, false),
        ("Dugo pritisni i zadrži", 3, 1, false), ("Pritisni i zadrži tipku", 2, 1, false), ("Zadrži", 0, 1, false),
        ("Zatim ponovi", 1, 1, false), ("Ponovi zadnju radnju", 0, 1, false), ("Molim te ponovi", 2, 1, false),
        ("Potvrdi odabir", 0, 1, true), ("Dvaput potvrdi", 1, 1, true), ("Dovrši postavljanje", 0, 1, true),
        ("Otvori vrata", 0, 1, false), ("Zatvori prozor", 0, 1, false), ("Održi govor", 0, 1, false),
        ("Izgovaraj polako", 0, 1, false), ("Posadi drvo", 0, 1, true),
        ("Sadrži oglase", 0, 0, false), ("Program sadrži oglase", 1, 0, false), ("On ponovi pitanje", 1, 0, false),
        ("Kad dovrši posao", 1, 0, false), ("On održi govor", 1, 0, false), ("da zadrži svog kapetana", 1, 0, false),
        ("Kako se izgovara ova riječ", 2, 1, false), ("On prevodi knjigu", 1, 0, false),
        ("Pretplata se obnovi svake godine", 2, 0, false), ("Kad otvoriš vrata", 1, 0, false),
        ("Postavljanje je dovršeno", 2, 0, false), ("Potvrđeno", 0, 0, false), ("On posadi drvo", 1, 0, false),
        // The review of the round. Commands: joined to one that is no third
        // person, wherever it stands; a button's name inside a clause; after
        // a word of sequence and its object; after "ne" in a command's
        // clause; after the pronoun ti and a word that urges
        ("Za više opcija dodirni i zadrži", 5, 1, false), ("Ponovno pokreni i dovrši instalaciju", 3, 1, true),
        ("Kliknite Dovrši za izlaz", 1, 1, true), ("Odaberite Zadrži obje datoteke", 1, 1, false),
        ("Gumb Ponovi", 1, 1, false), ("Potom zadrži tipku", 1, 1, false), ("Najprije dovrši prijavu", 1, 1, true),
        ("zatim je zadrži", 2, 1, false), ("a onda je ponovi", 3, 1, false), ("Pazi i ne ponovi grešku", 3, 1, false),
        ("Ti ponovi za mnom", 1, 1, false), ("Hajde ponovi", 1, 1, false), ("Barem zadrži to za sebe", 1, 1, false),
        // "let us" at the head of a clause, the present past it, of a verb
        // that lasts and of a word alone
        ("Ponovimo gradivo", 0, 1, false), ("Zadržimo se na tome", 0, 1, false), ("Otvorimo prozore", 0, 1, false),
        ("kad ponovimo gradivo", 1, 0, false), ("da zadržimo mjesto", 1, 0, false), ("Govorimo o smrti", 0, 0, false),
        ("zadržimo", 0, 0, false), ("otvorimo", 0, 0, false), ("kad otvorimo vrata", 1, 0, false),
        // The present after a verb that is a third person as well, and after
        // dugo and kratko, which open a command only before a gesture's verb
        ("On razmisli i zaključi da nema smisla", 3, 0, false), ("Dugo radi i završi tek navečer", 3, 0, false),
        ("Kratko zaključi da je sve u redu", 1, 0, false), ("Dugo odgovori nisu stizali", 1, 0, false),
        ("Baterija dugo izdrži bez punjenja", 2, 0, false), ("Nedavan događaj", 0, 0, false),
        // òtvoreno (the maintainer, 2026-12-23; the tester's list had otvòreno)
        // beside the crew's posadi, the name Zlatan
        ("otvoreno je", 0, 0, false), ("Zatvoreno", 0, 0, false), ("u posadi broda", 1, 0, false),
        ("Zlatan je zabio gol", 0, 0, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
        // Between commas the lone word is the verb ("To je, navodi, jedini
        // način"), and so it is with a period, after a quotation ("Sve je u
        // redu, navodi."); a heading has neither
        let aside = frontend.process(&chars("navodi"), Punctuation::Comma, false);
        assert_eq!(stress_of(&aside, 0), stress_of(&read(&frontend, "nàvodi"), 0));
        for punctuation in [Punctuation::None, Punctuation::Colon, Punctuation::Newline] {
            let heading = frontend.process(&chars("Navodi"), punctuation, false);
            assert_eq!(stress_of(&heading, 0), stress_of(&read(&frontend, "návodi"), 0), "{punctuation:?}");
        }

        for &(text, word, syllable, long) in places {
            let stress = stress_of(&read(&frontend, text), word);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {text}: {stress:?}"
            );
        }
        // An exclamation: the command after "ne" while the clause is at its
        // head, and the commands of raditi, saditi and kvariti, rising beside
        // the falling present (Školski rječnik: imp. rádi)
        let exclaimed =
            |text: &str, word: u16| stress_of(&frontend.process(&chars(text), Punctuation::Exclamation, false), word);
        assert!(matches!(exclaimed("I ne ponovi to više", 2)[..], [(1, _, false)]));
        for (text, word, marked) in [("Radi", 0, "rádi"), ("Ne radi to", 1, "rádi"), ("Sadi drveće", 0, "sádi")] {
            assert_eq!(exclaimed(text, word), stress_of(&read(&frontend, marked), 0), "{language:?} {text}!");
        }
        assert_eq!(exclaimed("Ne kvari mi dan", 1), stress_of(&read(&frontend, "kvári"), 0));
        assert_eq!(stress_of(&read(&frontend, "Radi u banci"), 0), stress_of(&read(&frontend, "rȃdi"), 0));
    }
}

/// The accent queue of 2026-12-21 (ISSUES.md I-78), marked for Croatian and
/// to hold in Serbian and Bosnian too: the forms of each word, small and in
/// capitals. Of smatrati the falling present beside the rising rest; of
/// restoran the bare form beside its cases; uobìčajen as the maintainer
/// corrected it on 2026-12-23.
#[test]
fn the_accent_queue_of_2026_12_21() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "restòran", "restorána", "restoránu", "restoránom", "restoráne", "restoráni", "restoránima",
        "dogòvorim", "dogòvoriš", "dogòvorimo", "dogòvoren", "dogòvorena", "dogòvoreno", "dogovòriti", "dogovòrio",
        "dogovòrila", "dogovòrili",
        "međuvrèmena", "međuvrèmenu", "međuvrèmenom", "međuvrèmenima", "međuvréme",
        "smȃtram", "smȃtraš", "smȃtra", "smȃtramo", "smȃtrate", "smátraju", "smátrati", "smátrao", "smátrala",
        "smátrali", "smátrajući", "smȃtran", "smȃtrana", "smátranje",
        "sȑdačan", "sȑdačna", "sȑdačno", "sȑdačni", "sȑdačnog", "sȑdačnim", "srdàčniji",
        "bankárstvo", "bankárstva", "bankárstvu", "bankárstvom",
        "náslovna", "náslovne", "náslovni", "náslovnoj", "náslovnu", "náslovnom", "náslovnih", "náslovno",
        "rȅdovan", "rȅdovna", "rȅdovno", "rȅdovni", "rȅdovne", "rȅdovnog", "rȅdovnim",
        "uobìčajen", "uobìčajena", "uobìčajeno", "uobìčajenom", "uobìčajenog", "uobìčajenih", "neuobìčajen",
        "neuobìčajeno", "uobičajèniji", "uobìčajenost", "uobìčajenosti", "uobìčajenošću", "neuobìčajenost",
        "neuobìčajenosti", "neuobìčajenošću",
        "blagòslovljen", "blagòslovljena", "blagòslovljeni", "blagòslovim", "blagòsloviš", "blagoslòviti",
        "blagoslòvio", "blagoslòvila",
        "návod", "návoda", "návodu", "návodom", "návodima",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?} {text}");
            }
        }
        // međuvrijéme, whose ije is one long syllable; the noun blȁgoslov
        // and the adjective restòranski stay on their syllables
        for (word, syllable, long) in
            [("međuvrijeme", 2, true), ("blagoslov", 0, false), ("blagoslova", 0, false), ("restoranski", 1, false)]
        {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {word}: {stress:?}"
            );
        }
    }
}

/// The accent queue of 2026-12-21 (ISSUES.md I-78) inside a clause: pita is
/// the verb pȋta unless the clause shows the pie pȉta, and Serbian and
/// Bosnian tell návodi, návode from nàvodi, nàvode as Croatian does (I-76).
#[test]
fn readings_by_context_of_the_accent_queue_of_2026_12_21() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        // the queue's own sentences
        ("Ovaj restoran radi", 1, "restòran"), ("Je li restoran otvoren", 2, "restòran"),
        ("Bio sam u restoranu", 3, "restoránu"), ("Jesi li još u restoranu", 4, "restoránu"),
        ("Čekam te pored restorana", 3, "restorána"), ("Iza restorana je park", 1, "restorána"),
        ("Ti su navodi netočni", 2, "návodi"), ("Jesu li navodi točni", 2, "návodi"),
        ("Toni navodi primjer", 1, "nàvodi"), ("Sustav automatski navodi izvor", 2, "nàvodi"),
        ("Možemo da se dogovorimo", 3, "dogòvorimo"), ("Dogovori se s njim", 0, "dogovòri"),
        // navodi and navode with the words of all three languages
        ("Ti su navodi netačni", 2, "návodi"), ("Postoje navodi da je novac nestao", 1, "návodi"),
        ("Navodi optužnice su neosnovani", 0, "návodi"), ("Odbacio je navode", 2, "návode"),
        ("Te navode odbacio je ministar", 1, "návode"), ("Policija ispituje navode o prevari", 2, "návode"),
        ("Kako se navodi u izveštaju", 2, "nàvodi"), ("Navodi se u saopštenju", 0, "nàvodi"),
        ("Mediji navode da je kriv", 1, "nàvode"), ("Zelenski navodi drugo", 1, "nàvodi"),
        ("Navodi", 0, "nàvodi"),
        // the pie
        ("Danas je pita za ručak", 2, "pȉta"), ("Jede mi se pita od jabuka", 3, "pȉta"),
        ("Jede mi se pita", 3, "pȉta"), ("Pita s domaćim sirom", 0, "pȉta"), ("Pita sa špinatom", 0, "pȉta"),
        ("Pita od kiselih jabuka", 0, "pȉta"), ("Topla pita čeka na stolu", 1, "pȉta"), ("Pita je vruća", 0, "pȉta"),
        ("Pita je već gotova", 0, "pȉta"), ("Pita je na stolu", 0, "pȉta"), ("Ispekla se pita", 2, "pȉta"),
        ("Ostala nam je pita", 3, "pȉta"), ("Pita se peče u pećnici", 0, "pȉta"), ("Pita zeljanica", 0, "pȉta"),
        // The review of the round. The pie with what is said of it after "je"
        // and "se", before them, and beside another food
        ("Kad je pita gotova izvadite je", 2, "pȉta"), ("Dok se pita peče", 2, "pȉta"),
        ("Neka se pita ohladi", 2, "pȉta"), ("Gotova je pita", 2, "pȉta"), ("Kako se pravi pita", 3, "pȉta"),
        ("Danas se jede pita", 3, "pȉta"), ("Pita mi je zagorjela", 0, "pȉta"), ("Pita će biti gotova", 0, "pȉta"),
        ("Pita je bila jako ukusna", 0, "pȉta"), ("Burek i pita", 2, "pȉta"), ("Pita bez glutena", 0, "pȉta"),
        // ... navodi the verb: what or that nothing is stated, which reasons;
        // amounts, complainants and claimants after or before navode
        ("Evo šta mediji navode o tome", 3, "nàvode"), ("Izveštaj ništa ne navodi o uzroku", 3, "nàvodi"),
        ("Ministar objašnjava i navodi koji su razlozi", 3, "nàvodi"), ("Navodi koji je razlog", 0, "nàvodi"),
        ("Banke navode iznose", 1, "nàvode"), ("Klijenti navode žalbe na buku", 1, "nàvode"),
        ("Kako navode tužbe", 1, "nàvode"),
        // ... and the noun
        ("Sumnja u navode policije", 2, "návode"), ("Odbacujemo navode", 1, "návode"),
        ("Navodi medija nisu tačni", 0, "návodi"), ("Navodi koji su se pojavili nisu tačni", 0, "návodi"),
        ("Navode koje je izneo odbacio je sud", 0, "návode"), ("Sud nije prihvatio navode", 3, "návode"),
        // blagoslovi: the wish, the command and the plural of the noun
        ("Bog te blagoslovi", 2, "blagòslovi"), ("Neka vas Bog blagoslovi", 3, "blagòslovi"),
        ("Blagoslovi nas", 0, "blagoslòvi"),
    ];
    // The verb, long wherever it stands
    #[rustfmt::skip]
    let asks: &[(&str, u16)] = &[
        ("Marko me pita što je sa ugovorom", 2), ("Mama pita jesi li gladan", 1),
        ("Tko te pita šta će sutra biti", 2), ("On je pita kako je", 2), ("On je pita za ručak", 2),
        ("Marko pita za ručak", 1), ("Pita za cijenu", 0), ("Ova pita koliko je sati", 1), ("On se pita gdje je", 2),
        ("Nitko ih ništa ne pita", 4), ("Turska pita za cijenu", 1), ("Dok jede pita me za posao", 2),
        ("Pita je li pita gotova", 0), ("Pita se je li to istina", 0), ("Pita od koga je pismo", 0),
        ("Pita s kim ideš", 0), ("Pita", 0),
        // The review of the round: a subject before "je", a waiter, a cook,
        // and the genitive plural pȋtā
        ("Mama je pita za ručak", 2), ("Marko je pita za večeru", 2), ("Konobar pita s lukom ili bez luka", 1),
        ("Naručili smo pet pita sa sirom", 3), ("Vrste pita od sira", 1), ("On se pita peče li se kruh", 2),
        ("Marko je pita gdje je bila", 2),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(stress_of(&read(&frontend, text), word), wanted, "{language:?} {text}");
        }
        for &(text, word) in asks {
            let stress = stress_of(&read(&frontend, text), word);
            assert!(matches!(stress[..], [(0, _, true)]), "{language:?} {text}: {stress:?}");
        }
        // A heading, and an accent written in the text, which wins
        for punctuation in [Punctuation::None, Punctuation::Colon, Punctuation::Newline] {
            let heading = frontend.process(&chars("Pita"), punctuation, false);
            assert!(matches!(stress_of(&heading, 0)[..], [(0, _, false)]), "{language:?} {punctuation:?}");
        }
        let written = stress_of(&read(&frontend, "Danas je pȋta za ručak"), 2);
        assert!(matches!(written[..], [(0, _, true)]), "{language:?}: {written:?}");
    }
}

/// emodži, which the bundled dictionary writes for emoji (a Croatian
/// tester's list of 2026-12-17, ISSUES.md I-77), is stressed on its o in
/// every form and every language; the rules had the bare word on its first
/// syllable and the other forms on the second.
#[test]
fn emodzi_is_stressed_on_the_o_in_every_form() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for word in ["emodži", "emodžija", "emodžiju", "emodžijem", "emodžiji", "emodžije", "emodžijima", "EMODŽI"]
        {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(matches!(stress[..], [(1, _, false)]), "{language:?} {word}: {stress:?}");
        }
    }
}

/// App names on the syllable English stresses, in every form (the
/// maintainer's report of 2026-12-15, ISSUES.md I-60): Notepad and others
/// the rules stressed in the middle; Telegram with a capital, beside the
/// Amazona, also the river, as before.
#[test]
fn app_names_are_stressed_as_in_english() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for word in [
            "Notepad",
            "notepad",
            "NOTEPAD",
            "Notepada",
            "Notepadu",
            "Notepadom",
            "Amazon",
            "Amazonu",
            "Amazonom",
            "Acrobat",
            "Acrobatu",
            "Deezer",
            "Deezeru",
            "Foobar",
            "Patreon",
            "Patreonu",
            "Binance",
            "Telegram",
            "Telegramu",
            "Telegrama",
            "Mastodon",
            "Mastodonu",
            "Instagram",
            "Instagramu",
            "Firefox",
            "Firefoxu",
        ] {
            assert_eq!(stressed_syllables(&read(&frontend, word)), [0], "{language:?} {word}");
        }
        assert_eq!(stress_of(&read(&frontend, "Pošalji na Telegram"), 2)[0].0, 0, "{language:?}");
        // The telegram: HJP and Školski rječnik tȅlegram, so the same
        assert_eq!(stress_of(&read(&frontend, "Poslao je telegram"), 2)[0].0, 0, "{language:?}");
        assert_eq!(stressed_syllables(&read(&frontend, "Amazona")), [2], "{language:?}");
    }
}

/// The accent queue of 2026-12-22 (ISSUES.md I-79): the maintainer's
/// Croatian list, to hold in Serbian and Bosnian too, in the forms it covers
/// (the maintainer's decision of 2026-12-22: of the forms the list names alone,
/// only nedostajalo takes its whole verb), with the ekavian spellings.
#[test]
fn the_accent_queue_of_2026_12_22() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "opravdánje", "opravdánja", "opravdánju", "opravdánjem", "opravdánjima",
        "ravnoprávnost", "ravnoprávnosti", "ravnoprávnošću",
        "uskrátiti", "uskrátim", "uskrátiš", "uskráti", "uskrátimo", "uskrátite", "uskráte", "uskrátio", "uskrátila",
        "ùskraćen", "ùskraćena",
        "ùništiti", "ùništim", "ùništi", "ùništio", "ùništila", "ùništili",
        "pòsjetiti", "pòsjetim", "pòsjetio", "pòsjetila", "pòsjećen", "pòsetiti", "pòsetim", "pòsetio",
        "táma", "táme", "támi", "támu", "támom", "dáma", "dáme", "dámi", "dámu", "dámama",
        "domjénak", "domjénka", "domjénku", "domjénkom", "domjénci", "domjénaka",
        "ambijènt", "ambijènta", "ambijèntu", "ambijèntom", "ambijènti", "ambijènata", "ambijèntima",
        "hidraùlika", "hidraùlike", "hidraùlici", "hidraùliku", "hidraùlikom", "hidroùlika",
        "velikòdušnost", "velikòdušnosti", "velikòdušnošću",
        "gostoprímstvo", "gostoprímstva", "gostoprímstvu", "gostoprímstvom",
        "gostoljùbiv", "gostoljùbiva", "gostoljùbivo", "gostoljùbivi", "gostoljùbivog", "gostoljùbivim",
        "pážnja", "pážnje", "pážnji", "pážnju", "pážnjom",
        "nedòstajati", "nedòstajem", "nedòstaješ", "nedòstaje", "nedòstajemo", "nedòstaju", "nedòstajao",
        "nedòstajala", "nedòstajalo", "nedòstajali",
        "pròveli",
        "spróvod", "spróvoda", "spróvodu", "spróvodom", "spróvodima",
        "snjéžilo", "snéžilo",
        "nàzdravljanje", "nàzdravljanja", "nàzdravljanju", "nàzdraviti", "nàzdravim", "nàzdravi", "nàzdravio",
        "nàzdravila", "nàzdravljam",
        "svježìna", "svježìne", "svježìnu", "svježìnom", "svežìna", "svežìne",
        "blještàvilo", "blještàvila", "blještàvilom", "bleštàvilo",
        "festìval", "festivála", "festiválu", "festiváli", "festiválom", "festiválima",
        "krȃj",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?} {text}");
            }
        }
        // The syllable and the length of the forms the list leaves as they
        // were: the other cases of kraj, the name Snježana, sniježilo (long
        // already), the noun ȕskrata, the other persons of nazdravljati, and
        // posjeti, posete, which are also the noun's
        for (word, syllable, long) in [
            ("posjeti", 0, false),
            ("posjete", 0, false),
            ("poseti", 0, false),
            ("posete", 0, false),
            ("kraja", 0, false),
            ("kraju", 0, false),
            ("krajem", 0, false),
            ("Snježana", 0, false),
            ("sniježilo", 0, true),
            ("uskrata", 0, false),
            ("nazdravljaš", 1, false),
        ] {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {word}: {stress:?}"
            );
        }
    }
}

/// The accent queue of 2026-12-23 (ISSUES.md I-81): units of length and mass
/// on their first syllable in every case, in Croatian, and in Serbian and
/// Bosnian by the maintainer's rule of the same day (I-86).
#[test]
fn the_accent_queue_of_2026_12_23() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let metres = ["ar", "ra", "ru", "re", "rom", "ri", "ara", "rima"];
        let grams = ["", "a", "u", "e", "om", "i", "ima"];
        for (stem, endings) in [
            ("kȉlomet", &metres[..]),
            ("mìlimet", &metres[..]),
            ("dècimet", &metres[..]),
            ("dèkamet", &metres[..]),
            ("kȉlogram", &grams[..]),
            ("dèkagram", &grams[..]),
            ("mìligram", &grams[..]),
            ("mȅtar", &["a"][..]),
        ] {
            for ending in endings {
                let marked = format!("{stem}{ending}");
                let plain: String = marked.chars().map(unmarked).collect();
                let wanted = stress_of(&read(&frontend, &marked), 0);
                assert!(matches!(wanted[..], [(0, _, false)]), "{marked}: {wanted:?}");
                for text in [plain.clone(), plain.to_uppercase()] {
                    assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{text}");
                }
            }
        }
        for word in ["metar", "metra", "metru", "metre", "metrom", "metri", "metrima"] {
            assert!(matches!(stress_of(&read(&frontend, word), 0)[..], [(0, _, false)]), "{word}");
        }
        for (text, unit) in [
            ("Do cilja ima pet metara", 4),
            ("Prešli smo deset kilometara", 3),
            ("Kupi pola kilograma brašna", 2),
            ("Narezati dvadeset dekagrama sira", 2),
        ] {
            assert!(matches!(stress_of(&read(&frontend, text), unit)[..], [(0, _, false)]), "{text}");
        }
    }
}

/// The second accent queue of 2026-12-23 (ISSUES.md I-85): the maintainer's
/// Croatian list, to hold in Serbian and Bosnian too, in every form of each
/// word (the maintainer's decision), with the ekavian spellings.
#[test]
fn the_second_accent_queue_of_2026_12_23() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "aréna", "aréne", "aréni", "arénu", "arénom", "arénama",
        "zàpjevati", "zàpjevam", "zàpjevamo", "zàpjevaju", "zàpjevaj", "zàpjevao", "zàpjevala", "zàpevamo",
        "sánjati", "sȃnjam", "sȃnjaš", "sȃnjamo", "sánjaju", "sánjao", "sánjala", "sánjali",
        "čȃst", "čȃsti", "čȃšću", "částima", "strȃst", "strȃsti", "strȃšću", "strástima",
        "Mercédes", "Mercédesa", "Mercédesu", "Mercédesom",
        "vòziti", "vȍzim", "vȍziš", "vȍzimo", "vȍze", "vòzio", "vòzila", "vȍžen",
        "vóžnja", "vóžnje", "vóžnji", "vóžnju", "vóžnjom",
        "siròtinja", "siròtinje", "siròtinju", "siròmah", "siromáha", "siromáhu", "siromáhom", "siromási",
        "trȇsti", "trésem", "trése", "trésu", "trȇsao", "trésla", "trȇsli",
        "nápor", "nápora", "nápori", "náporima", "Lùkač", "nóta", "nóte", "nótu", "nótama", "hrána", "hráne", "hránu",
        "pr̀vak", "prváka", "prváku", "prváci", "prvácima", "knédla", "knédle", "knédlu",
        "zȃvjesa", "zȃvjese", "zȃvjesu", "zȃvesa", "zȃvese",
        "ugòstitelj", "ugòstitelja", "ugòstitelji", "ugòstiteljima", "kulìsa", "kulìse", "kulìsu",
        "Šenkòvski", "Šenkòvskog", "Šenkòvska",
        "nevjeròjatan", "nevjeròjatna", "nevjeròjatno", "nevjeròjatnih", "nevjeròvatno", "neveròvatnih",
        "mlàdenac", "mlàdenca", "mlàdenci", "mlàdencima", "zȁhvala", "zȁhvale", "zȁhvalu", "zȁhvalom",
        "počétak", "počétka", "počétaka", "požrtvóvnost", "požrtvóvnosti", "gostióna", "gostióne", "gostiónu",
        "bȋvši", "bȋvša", "bȋvše", "bȋvšeg", "bȋvšim", "obrazovánje", "obrazovánja", "obrazovánju",
        "názor", "názora", "Názorova", "Názorovoj", "Néda",
        "pròvesti", "pròveo", "pròvela", "pròvelo", "pròveli", "pròvele", "renòvirana", "renòviran", "renòvirano",
        "kolègica", "kolègice", "kolègicu", "koléga", "kolége", "kolégi", "kolégu", "kolégama",
        "bùtik", "butíka", "butíku", "butíci", "butícima", "dijàspora", "dijàspore", "dijàspori", "pȏst",
        "nȅzaobilazan", "nȅzaobilazna", "nȅzaobilazno", "kasèta", "kasète", "kasètu", "kazèta", "kazète",
        "náslovnica", "náslovnice", "náslovnici", "napísati", "napísao", "napísala", "nȉkoliko", "nȅkoliko",
        "sȇrija", "sȇrije", "sȇriju", "avénija", "avénije", "bȏd", "bȏda", "bódovi", "bódova", "bódovima",
        "Danijéla", "Danijélu", "kreatívnost", "kreatívnosti", "emócija", "emócije", "emócijama",
        "námjernica", "námjernice", "námirnica", "námirnice", "iskljùčivo", "iskljùčiv", "iskljùčiva",
        "pósljednja", "pósljednji", "pósljednje", "pósljednjih", "póslednja", "orànica", "orànice",
        "ukràden", "ukràdena", "ukràdeno", "zȃbava", "zȃbave", "zȃbavi", "zȃbavu", "dȏba", "dȏbu",
        "kolùmna", "kolùmne", "kolùmnu", "skȗpo", "skȗpog", "turnéja", "turnéje", "turnéju", "dátum", "dátuma", "dátumi",
        "objàšnjavam", "objàšnjava", "objàšnjavamo", "objašnjávaju", "objašnjávati", "objašnjávao",
        "objašnjávaj", "objašnjávajte", "prilagođávaj", "Danijélin", "Danijélina", "Matèjina", "Pètkov",
        "magnézija", "magnéziju", "prestrášno", "prestrášan", "prestrášna",
        "arsènal", "arsenála", "arsenálu", "arsenáli", "dóslovno", "dóslovan", "dóslovni",
        "òtvoren", "òtvorena", "òtvoreno", "òtvorenih", "òtvorenim", "otvòriti", "otvòrio",
        "isúšiti", "isúšio", "isúšila", "Jána", "Jáne", "Jȃn", "Sára", "Sáre", "Sáru",
        "dijagnóza", "dijagnóze", "dijagnózu", "prilagođávati", "prilagòđavam", "prilagòđavamo", "prilagođávaju",
        "pìjun", "pijúna", "pijúni", "kupòvina", "kupòvine", "kupòvinu", "pȃmćenje", "pȃmćenja", "zȃliha", "zȃlihe",
        "šampánjac", "šampánjca", "šampánjci",
        "prèdlažem", "prèdlaže", "prèdlažemo", "prèdlažu", "predlágati", "predlágao", "predláži",
        "genèral", "generála", "generáli", "generálima", "Pètko", "bezòbrazan", "bezòbrazna", "bezòbrazno",
        "bíla", "bȋli", "bȋlo", "bȋle", "mȏj", "mòja", "mòji", "mòjoj", "mòjem", "mòjih",
        "kòstim", "kostíma", "kostími", "kostímima", "Matèja", "Matèje", "Matèa", "Matèe", "léđa", "léđima",
        "Dȁmir", "Dȁmira", "Dȁmiru", "Dȁmirom", "Hrvàtica", "Hrvàtice", "Hrvàticu",
        "náredni", "náredna", "nárednu", "nárednih", "debìtant", "debitànata", "njȇn", "njȇna", "njȇnom", "njȇnoj",
        "sazrijévanje", "sazrijévanja", "súsjed", "súsjeda", "súsjedi", "súsjedima", "súsed", "súsedi",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).filter(|&c| c != '\u{300}').collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                // NEDA in capitals is as well "ne da"
                if text != "NEDA" {
                    assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?} {text}");
                }
            }
        }
        // espresso, whose stress is an English word's; Lidl, whose l is a
        // syllable; and what the list leaves as it was: magnezij, the noun
        // skup, the name Danijel, the day pétka
        for (word, syllable, long) in [
            ("espresso", 1, false),
            ("Lidl", 0, true),
            ("Lidla", 0, true),
            ("skup", 0, false),
            ("Danijel", 0, false),
            ("petka", 0, true),
            ("postovi", 0, false),
        ] {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {word}: {stress:?}"
            );
        }
    }
}

/// The second accent queue of 2026-12-23 (ISSUES.md I-85) inside a clause:
/// Sanja the name and sanja the verb, pȏst the fast and pȍst on the web, and
/// the spellings its words share with others: časti, zabavi, kostima, Petka,
/// and the men Danijel and Matej.
#[test]
fn readings_by_context_of_the_second_accent_queue_of_2026_12_23() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        // the queue's own sentences
        ("Zovem se Sanja", 2, "Sȁnja"), ("Ja sam Sanja", 2, "Sȁnja"), ("Ona se zove Sanja", 3, "Sȁnja"),
        ("Njeno ime je Sanja", 3, "Sȁnja"), ("On sanja o sreći", 1, "sȃnja"), ("Sanjam da smo zajedno", 0, "sȃnjam"),
        ("Sanjali smo o ponovnom okupljanju", 0, "sánjali"),
        // the name at the head, and the verb
        ("Sanja je došla", 0, "Sȁnja"), ("Sanja", 0, "Sȁnja"), ("Sanja i Marko sanjaju", 0, "Sȁnja"),
        ("SANJA HORVAT", 0, "Sȁnja"), ("Sanja sanja o moru", 0, "Sȁnja"), ("Sanja sanja o moru", 1, "sȃnja"),
        ("Sanja o sreći", 0, "sȃnja"), ("Sanja da leti", 0, "sȃnja"), ("Sanja li o moru", 0, "sȃnja"),
        ("Sanja lijepe snove", 0, "sȃnja"), ("ONA SANJA", 1, "sȃnja"), ("Netko sanja", 1, "sȃnja"),
        // the fast
        ("Post", 0, "pȏst"), ("Korizmeni post traje četrdeset dana", 1, "pȏst"), ("Danas je post", 2, "pȏst"),
        ("Post i molitva", 0, "pȏst"), ("Strogi post", 1, "pȏst"), ("Veliki post počinje sutra", 1, "pȏst"),
        // the post on the web
        ("Objavi post", 1, "pȍst"), ("Novi post na Facebooku", 1, "pȍst"), ("Moj zadnji post", 2, "pȍst"),
        ("Podijeli post", 1, "pȍst"), ("Izbriši post", 1, "pȍst"), ("Napisao je post o tome", 2, "pȍst"),
        ("Post je objavljen jučer", 0, "pȍst"), ("Komentiraj ovaj post", 2, "pȍst"), ("Washington Post piše", 1, "pȍst"),
        ("Post festum", 0, "pȍst"),
        // honour, and who treats
        ("Riječ časti", 1, "čȃsti"), ("Odbor časti", 1, "čȃsti"), ("Kuća časti", 1, "čȁsti"), ("Tko časti", 1, "čȁsti"),
        ("Danas on časti pićem", 2, "čȁsti"), ("Odrekao se časti", 2, "čȃsti"),
        // the party, and amusing
        ("Bili smo na zabavi", 3, "zȃbavi"), ("Na zabavi se plesalo", 1, "zȃbavi"), ("Zabavi se", 0, "zȁbavi"),
        ("Žele da se zabave", 3, "zȁbave"), ("Zabave se održavaju petkom", 0, "zȃbave"),
        ("Film će vas zabavi", 3, "zȁbavi"),
        // the bones, and the costume
        ("Osjećam to u kostima", 3, "kòstima"), ("Jakim kostima treba kalcij", 1, "kòstima"),
        ("Bol u kostima i zglobovima", 2, "kòstima"), ("Izložba kostima", 1, "kostíma"),
        ("Došao je bez kostima", 3, "kostíma"),
        // Petko, and the day
        ("Vidio sam Petka", 2, "Pètka"), ("Vidimo se do petka", 3, "pétka"), ("Petkom ne radim", 0, "pétkom"),
        // the men
        ("Evanđelje po Mateju", 2, "Màteju"), ("Izložba fotografa Mateja Grgića", 2, "Màteja"),
        ("Knjiga proroka Danijela", 2, "Dànijela"), ("Dragi Danijele", 1, "Dànijele"), ("Danijele", 0, "Dànijele"),
        ("Sestra Danijela je tu", 1, "Danijéla"), ("Draga Danijela", 1, "Danijéla"), ("Čekam Mateju", 1, "Matèju"),
        // An independent review of the first version found these read wrongly
        ("Pridruži se zabavi!", 2, "zȃbavi"), ("Posvetio se zabavi i glazbi", 2, "zȃbavi"),
        ("Pridružite nam se zabavi", 3, "zȃbavi"), ("Neka se djeca dobro zabave", 4, "zȁbave"),
        ("Zabavi djecu dok kuham", 0, "zȁbavi"), ("Idu van i zabave se", 3, "zȁbave"),
        ("Neka se održe zabave", 3, "zȃbave"), ("Kaže da zabave nema", 2, "zȃbave"),
        ("Stvori post", 1, "pȍst"), ("Odgovori na post", 2, "pȍst"), ("Post je uklonjen", 0, "pȍst"),
        ("Trajno izbriši post", 2, "pȍst"), ("Pročitaj post o molitvi", 1, "pȍst"), ("Super post", 1, "pȍst"),
        ("Trumpov post izazvao je bijes", 1, "pȍst"), ("Post Ane Horvat", 0, "pȍst"), ("Post o zdravlju", 0, "pȍst"),
        ("WASHINGTON POST", 1, "pȍst"), ("Pripremam se za post", 3, "pȏst"),
        ("Pročitala sam da post čisti tijelo", 3, "pȏst"), ("Post je po šerijatu obavezan", 0, "pȏst"),
        ("Post od šesnaest sati", 0, "pȏst"),
        ("Danas je Sveta Petka", 3, "pétka"), ("Od Ponedjeljka do Petka", 3, "pétka"),
        ("Poruka od Danijela", 2, "Dànijela"), ("Kod Mateja je zabava", 1, "Màteja"),
        ("Hvala Danijelu na pomoći", 1, "Dànijelu"), ("Poruka za Danijelu", 2, "Danijélu"),
        ("Bok Mateju", 1, "Màteju"), ("Rođendan Danijele Horvat", 1, "Danijéle"),
        ("Šef nas časti", 2, "čȁsti"), ("Tko danas časti", 2, "čȁsti"), ("Časti kavu", 0, "čȁsti"),
        ("Tko ima časti", 2, "čȃsti"), ("Bez trunke časti sve je uništio", 2, "čȃsti"),
        ("Kostima treba kalcij", 0, "kòstima"), ("Glumcima kostima nije dosta", 1, "kostíma"),
        ("Sanja sanja san", 0, "Sȁnja"), ("Sanja sanja san", 1, "sȃnja"), ("Sanja ne voli snove", 0, "Sȁnja"),
        ("HRVATSKA SANJA FINALE", 1, "sȃnja"),
        // Danijela the man's genitive and accusative on the first syllable, the
        // woman on the third (the maintainer, 2026-12-23; the first two are the
        // maintainer's sentences)
        ("Zaljubila sam se u Danijela", 4, "Dànijela"), ("Pozdravljam moga brata Danijela", 3, "Dànijela"),
        ("Volim Danijela", 1, "Dànijela"), ("Upoznao sam Danijela", 2, "Dànijela"),
        ("Jučer sam upoznala Danijela", 3, "Dànijela"), ("Nazovi Danijela", 1, "Dànijela"),
        ("Sjećam se Danijela", 2, "Dànijela"), ("Ana voli Danijela", 2, "Dànijela"),
        ("Kralj je bacio Danijela u jamu", 3, "Dànijela"), ("Danijela sam upoznao jučer", 0, "Dànijela"),
        ("Nema Danijela", 1, "Dànijela"), ("Danijela nije bilo", 0, "Dànijela"),
        ("Auto našeg susjeda Danijela", 3, "Dànijela"), ("Upoznao sam Marka i Danijela", 4, "Dànijela"),
        ("Volim Mateja", 1, "Màteja"),
        ("Zove Danijela", 1, "Danijéla"), ("Nazvala je Danijela", 2, "Danijéla"), ("Ja sam Danijela", 2, "Danijéla"),
        ("Volim te Danijela", 2, "Danijéla"), ("Koga voli Danijela", 2, "Danijéla"),
        ("Susjeda Danijela nas je pozvala", 1, "Danijéla"), ("Danijela nema vremena", 0, "Danijéla"),
        ("Cijelog dana Danijela spava", 2, "Danijéla"), ("Iz tog razloga Danijela šuti", 3, "Danijéla"),
        ("Idem u Rijeku i Danijela ide sa mnom", 4, "Danijéla"), ("Vidim da Danijela spava", 2, "Danijéla"),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(stress_of(&read(&frontend, text), word), wanted, "{language:?} {text}");
        }
        // An accent written in the text wins
        let written = stress_of(&read(&frontend, "Zovem se Sȃnja"), 2);
        assert!(matches!(written[..], [(0, _, true)]), "{language:?}: {written:?}");
    }
}

/// The third accent queue of 2026-12-23 (ISSUES.md I-86): the maintainer's
/// Croatian list, in every form of each word, with the words formed from them,
/// to hold in Serbian and Bosnian too, with the ekavian spellings.
#[test]
fn the_third_accent_queue_of_2026_12_23() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "pròpao", "pròpala", "pròpalu", "pròpalog", "pròpalom", "pròpali", "blȗdnik", "blȗdnika", "blȗdniče", "blȗdnici",
        "blȗdničenje", "blȗdničenja", "blȗdničiti", "blȗdničio", "nȍvinar", "nȍvinara", "nȍvinaru", "nȍvinari", "nȍvinarima",
        "budàla", "budàle", "budàli", "budàlu", "budàlom", "budàlama", "bȕdalo", "distànca", "distànce", "distànci", "distàncu",
        "svíđati", "svȋđa", "svȋđam", "svȋđaš", "svíđaju", "svíđao", "svíđala", "svíđalo", "svíđali",
        "víđati", "vȋđam", "vȋđa", "víđaju", "víđao", "víđala", "víđali", "intíma", "intíme", "intími", "intímu", "intímom",
        "stȃlno", "stálan", "stálna", "stȃlni", "stȃlne", "stȃlnog", "stȃlnih", "Bȅograđani", "Bȅograđanin", "Bȅograđana",
        "Bȅograđanima", "Bȅograđanka", "Bȅograđanke", "lùdara", "lùdare", "lùdaru", "mȇdij", "mȇdija", "mȇdiji", "mȇdijima",
        "laboratórij", "laboratórija", "laboratóriju", "laboratóriji", "tvórnica", "tvórnice", "tvórnici", "brȃk", "brȃka",
        "brȃkom", "brȃčni", "brȃčna", "brȃčnog", "brȃčnih", "žèna", "žène", "žènu", "žènom", "žènama", "žȅno",
        "náučnik", "náučnika", "náučnici", "náučnicima", "náučnica", "náučnicu", "vukojèbina", "vukojèbini", "vukojèbinu",
        "fantázija", "fantázije", "fantáziju", "proročànstvo", "proročànstva", "proročànstvima", "proròčanstava",
        "mráčan", "mráčna", "mráčno", "mrȃčni", "mrȃčnog", "mrȃčnih", "jugoslòven", "jugoslovéna", "jugoslovénu",
        "jugoslovéni", "jugoslàven", "jugoslavéni", "zátvor", "zátvora", "zátvoru", "zátvorom", "zátvorima",
        "osuđènica", "osuđènice", "osuđènicu", "osuđènik", "osuđeníka", "osuđeníci", "osuđeníke", "ȍsuđeniče",
        "máfija", "máfije", "máfiju", "mafijáš", "mafijáša", "mafijáši", "mafijàšica", "mafijàšice", "krílo", "kríla", "krílu",
        "krílima", "tígar", "tígra", "tígrovi", "tígrova", "tígrovima", "sȋn", "sȋna", "sȋne", "sȋnom", "sȋnu", "lȋst",
        "vijȇst", "vijȇsti", "ùpit", "ùpiti", "ùpitima", "upítati", "upítao", "priùpitam", "priùpita", "priùpitamo",
        "priupítati", "priupítala", "pirotèhnika", "pirotèhnike", "pirotèhnici", "pirotèhniku", "dòpušten", "dòpuštenog",
        "dòpušteno", "dòpuštenim", "dopùstiti", "dopùstio", "proùzročiti", "proùzročio", "proùzročila", "proùzroči",
        "proùzročim", "proùzročen", "sredstáva", "sretstáva", "kȃt", "kȃta", "kȃtom", "nȃjte", "svjèdok", "svjedòka",
        "svjedòku", "svjedòci", "svjedòcima", "svjedòke",
        // the related words the maintainer named after the queue
        "ȉntiman", "ȉntimna", "ȉntimno", "ȉntimnih", "mȇdijski", "mȇdijska", "mȇdijskog", "mȇdijskih", "mȇdijskim",
        "jugoslòvenski", "jugoslòvenska", "jugoslòvenskog", "jugoslòvenskih", "jugoslàvenski", "jugoslàvenske",
        "pirotèhničar", "pirotèhničara", "pirotèhničaru", "pirotèhničari", "pirotèhničarima", "zátvorski", "zátvorska",
        "zátvorskog", "zátvorskih", "zátvorskoj", "zatvorènik", "zatvoreníka", "zatvoreníci", "zatvoreníke", "zatvoreníkom",
        "zȁtvoreniče", "blȗdnica", "blȗdnice", "blȗdnicu", "blȗdnicom", "blȗdnicama",
        "dòpustim", "dòpustiš", "dòpustimo", "dòpuste",
        // the words formed from them, after HJP and Školski rječnik
        "blȗd", "blȗda", "blȗdan", "blúdna", "blȗdni", "blȗdnog", "blȗdničin", "blȗdnički", "brakolómstvo",
        "brakorázvodni", "brakorázvodna", "budàlast", "budàlasto", "budaláština", "budaláštine", "intímnost",
        "intímnosti", "intímnošću", "jednòkatnica", "jednòkatnice", "jednòkatni", "višèkatnica", "višèkatnici",
        "jugoslòvenka", "jugoslòvenke", "jugoslòvenku", "jugoslàvenka", "jugoslovénstvo", "jugoslavénstvo", "krílce",
        "krílca", "krȋlni", "labòrantica", "laboratórijski", "laboratórijske", "laboratórijskih", "lȋšće", "lȋšća",
        "lístak", "lístka", "mafìjaški", "mafìjaškog", "mafijáštvo", "mrȃčnjak", "mrȃčnjaka", "mrȃčnjački",
        "mrȃčnjaštvo", "mráčnost", "mráčiti", "mráčio", "mrȃčim", "pomráčiti", "pòmračim", "pòmračen", "zamráčiti",
        "zàmračen", "náučnički", "nedopùstiv", "nedopùstivo", "novinárstvo", "novinárstva", "pirotèhničarka",
        "pròpadanje", "dopúštati", "dòpuštam", "dòpušta", "dòpuštamo", "dopúštaju", "dopúštao", "dopúštala",
        "dopúštanje", "osúditi", "osúdio", "osúdila", "osúdili", "òsudim", "òsuđen", "òsuđena", "pròpadati", "pròpada",
        "pròpadaju", "pròpadao", "pròricati", "pròricao", "pròricanje", "proročànski", "proročànska", "sȋnovski",
        "stálež", "stáleža", "stáležom", "stálnost", "stálnosti", "svjedočànstvo", "svjedočànstva", "svjedòčanstava",
        "svjèdočenje", "svjèdočenju", "tvórničar", "tvórničara", "tvórničarka", "ustáliti", "ùstalim", "ùstaljen",
        "ustálio", "ùpitan", "ùpitna", "ùpitno", "ùpitni", "ùzrokovati", "ùzrokuje", "ùzrokuju", "ùzrokovao",
        "ùzrokovan", "proùzrokovati", "proùzrokovao", "proùzrokovano", "vjȇsnik", "vjȇsnika", "vjȇsnici", "zatvorènica",
        "zatvorènice", "zatvorènicu", "bȅograđanski", "multìmedija", "multìmediju",
        // the three words of the maintainer's answer
        "uzròčiti", "uzròčio", "uzròčila", "ùzročim", "ùzroče", "ùzročen", "zatvorenìštvo", "zatvorenìštva", "fantázijski",
        "fantázijska", "fantázijskih",
        "mrȃk", "mrȃka", "tvórnički", "tvórničkih", "žȇnka", "lȉstopad",
    ];
    // Ekavian spellings
    #[rustfmt::skip]
    const EKAVIAN: &[&str] = &[
        "svèdok", "svedòka", "svedòci", "svedòcima", "vȇst", "vȇsti", "vȇsnik", "vȇsnici", "svedočànstvo", "svedočànstva",
        "svèdočenje",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS.iter().chain(EKAVIAN) {
            let plain: String = marked.chars().map(unmarked).filter(|&c| c != '\u{300}').collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?}: {text}");
            }
        }
        // Short as before: the plurals in -ovi and the list
        for word in ["brakovi", "katovi", "listovi", "sinovi", "lista", "liste", "sredstvo", "sredstva"] {
            let stress = stress_of(&read(&frontend, word), 0);
            assert!(matches!(stress[..], [(0, _, false)]), "{language:?} {word}: {stress:?}");
        }
    }
    // No language keeps the length after the accent (nȍvinār, zatvorènīk) since
    // I-199, but for the words of LONG_AFTER
    for word in ["novinar", "zatvorenik", "svjedočanstava", "intimnost", "medijski"] {
        for language in THREE {
            let vowels = nuclei(&read(&Frontend::new(language), word));
            assert!(vowels.iter().all(|vowel| vowel.stressed || !vowel.is_long), "{language:?} {word}");
        }
    }
}

/// The third accent queue of 2026-12-23 (ISSUES.md I-86) inside a clause:
/// spellings that belong to a word of the queue and to another one.
#[test]
fn readings_by_context_of_the_third_accent_queue_of_2026_12_23() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("Stigao nam je veliki broj upita", 5, "ùpita"), ("Htio sam te nešto upitati", 4, "upítati"),
        ("Želim da te nešto priupitam", 4, "priùpitam"), ("Imamo pet upita", 2, "ùpita"),
        ("Nakon vašeg upita javit ćemo se", 2, "ùpita"), ("Bez upita nema odgovora", 1, "ùpita"),
        ("Obrada upita traje dva dana", 1, "ùpita"), ("Slanje upita", 1, "ùpita"), ("Tekst upita", 1, "ùpita"),
        ("Upita je bilo previše", 0, "ùpita"), ("Upita ima mnogo", 0, "ùpita"), ("Nema više upita", 2, "ùpita"),
        ("Vrsta upita", 1, "ùpita"), ("Povijest poziva i upita koje primamo", 3, "ùpita"),
        ("Zbog brojnih upita kasnimo", 2, "ùpita"), ("Hvala na slanju upita", 3, "ùpita"),
        ("Primili smo mnogo upita kako se prijaviti", 3, "ùpita"), ("Kako poslati više od jednog upita", 5, "ùpita"),
        ("Rezultat upita je prazan", 1, "ùpita"), ("Pošalji nam detalje upita da ti pomognemo", 3, "ùpita"),
        ("Upita Ivan", 0, "ùpita"), ("upita ga boginja", 0, "ùpita"), ("Upita me kako sam", 0, "ùpita"),
        ("Marko upita gdje je knjiga", 1, "ùpita"), ("Onda upita konobara za račun", 1, "ùpita"),
        ("On priđe i upita ga kako se zove", 3, "ùpita"), ("Učitelj upita učenike o zadaći", 1, "ùpita"),
        ("Žena upita prodavača za cijenu", 1, "ùpita"), ("Da te netko upita što radiš", 3, "ùpita"),
        ("Majka ga upita je li gladan", 2, "ùpita"), ("Zatim ih upita da mu kažu boju", 2, "ùpita"),
        ("Upita je kako se zove", 0, "ùpita"), ("Djevojka tiho upita može li ući", 2, "ùpita"),
        ("Neka upita recepciju", 1, "ùpita"), ("Tada upita Ana gdje smo bili", 1, "ùpita"),
        ("Ptica ima dva krila", 3, "kríla"), ("Krila su mu slomljena", 0, "kríla"), ("Dobio je krila", 2, "kríla"),
        ("Ljubav joj je dala krila", 4, "kríla"), ("Dao mi je krila", 3, "kríla"), ("Krila se otvaraju", 0, "kríla"),
        ("Šire se krila", 2, "kríla"), ("Ptica je krila raširila", 2, "kríla"), ("Raširila su se krila", 3, "kríla"),
        ("Pileća krila", 1, "kríla"), ("Krila aviona su duga", 0, "kríla"), ("Red Bull ti daje krila", 4, "kríla"),
        ("Tvoje vrijeme ima krila", 3, "kríla"), ("Anđeo je raširio krila", 3, "kríla"),
        ("Orao je sklopio krila", 3, "kríla"), ("Vidio sam krila leptira", 2, "kríla"),
        ("Skupljena krila", 1, "kríla"), ("Krila se spajaju s trupom", 0, "kríla"), ("To su bila krila", 3, "kríla"),
        ("Krila je sklopio", 0, "kríla"), ("Krila se tope na suncu", 0, "kríla"), ("Ovo je dio krila", 3, "kríla"),
        ("Krila je istinu od svih", 0, "krȉla"), ("Dugo se krila u podrumu", 2, "krȉla"),
        ("Ona je krila pismo", 2, "krȉla"), ("Nikad nisam ništa krila", 3, "krȉla"),
        ("Krila sam se iza vrata", 0, "krȉla"), ("Zašto si to krila od mene", 3, "krȉla"),
        ("Rekao je da je krila istinu", 4, "krȉla"), ("Priznala je da je krila novac", 4, "krȉla"),
        ("Djeca su se krila iza stabla", 3, "krȉla"), ("Nije krila suze", 1, "krȉla"),
        ("Nije krila zadovoljstvo", 1, "krȉla"), ("Ana je krila trudnoću", 2, "krȉla"),
        ("Policija je krila dokaze", 2, "krȉla"), ("Škola je krila podatke", 2, "krȉla"),
        ("Krila se od policije", 0, "krȉla"), ("Istina se krila u detaljima", 2, "krȉla"),
        ("Gdje si se krila", 3, "krȉla"), ("Vlada je krila izvještaj", 2, "krȉla"),
        ("Lagala je i krila istinu", 3, "krȉla"), ("Ona se krila", 2, "krȉla"),
        ("Marija nije krila da je sretna", 2, "krȉla"), ("Lijevo krilo", 1, "krílo"),
        ("Krilo je slomljeno", 0, "krílo"), ("Sjela mu je u krilo", 4, "krílo"), ("Slomilo se krilo", 2, "krílo"),
        ("Slomljeno je krilo", 2, "krílo"), ("Otvara se krilo prozora", 2, "krílo"),
        ("Istočno krilo zgrade", 1, "krílo"), ("Desno je krilo jače", 2, "krílo"),
        ("Što se krilo iza vrata", 2, "krȉlo"), ("Tu se krilo blago", 2, "krȉlo"),
        ("Dijete je krilo igračku", 2, "krȉlo"), ("Ministarstvo je krilo podatke", 2, "krȉlo"),
        ("Zatvori prozor", 0, "zatvòri"), ("Zatvori", 0, "zatvòri"), ("Molim te zatvori vrata", 2, "zatvòri"),
        ("Zatvori sve kartice", 0, "zatvòri"), ("Zatvori i spremi", 0, "zatvòri"), ("Zatvori su puni", 0, "zátvori"),
        ("Hrvatski zatvori su pretrpani", 1, "zátvori"), ("Svi zatvori u zemlji", 1, "zátvori"),
        ("Logori i zatvori", 2, "zátvori"), ("Zatvori i logori bili su puni", 0, "zátvori"),
        ("Zatvori nisu hoteli", 0, "zátvori"), ("Tajni zatvori CIA-e", 1, "zátvori"),
        ("Novinari ulaze u zatvore", 3, "zátvore"), ("Država gradi nove zatvore", 3, "zátvore"),
        ("Kaznionice i zatvore", 2, "zátvore"), ("Obilazi zatvore", 1, "zátvore"),
        ("Novinar Večernjeg lista", 2, "lȋsta"), ("Izvadi podatke iz lista", 3, "lȋsta"),
        ("Prema pisanju lista Bild", 2, "lȋsta"), ("Urednik lista dao je ostavku", 1, "lȋsta"),
        ("Pet lista", 1, "lȋsta"), ("Imam dva lista papira", 2, "lȋsta"),
        ("Glasovanje s kandidacijskih lista", 3, "lȋsta"), ("Broj lista", 1, "lȋsta"),
        ("protiv ovog lista", 2, "lȋsta"), ("Naslovnica Jutarnjeg lista", 2, "lȋsta"),
        ("Piše u Jutarnjem listu", 3, "lístu"), ("Na glasačkom listu", 2, "lístu"),
        ("Piše na bijelom listu papira", 3, "lístu"), ("U Novom listu", 2, "lístu"),
        ("Dao je izjavu Večernjem listu", 4, "lȋstu"), ("S Jutarnjim listom", 2, "lȋstom"), ("Kata je tu", 0, "Káta"),
        ("Kata kuha", 0, "Káta"), ("Kuća ima dva kata", 3, "kȃta"), ("Do zadnjeg kata", 2, "kȃta"),
        ("Na drugom katu", 2, "kátu"), ("Živim na katu", 2, "kátu"), ("Brak je sklopljen", 0, "brȃk"),
        ("U braku su deset godina", 1, "bráku"), ("O braku i obitelji", 1, "bráku"),
        ("Osuđenici su pobjegli", 0, "osuđeníci"), ("Pomozi mladoj osuđenici", 2, "osuđènici"),
        ("Žena je došla", 0, "žèna"), ("Pet žena je došlo", 1, "žéna"), ("Mnogo žena radi", 1, "žéna"),
        ("Ima mnogo budala", 2, "budála"), ("Kakva budala", 1, "budàla"), ("Pet svjedoka je čulo", 1, "svjedóka"),
        ("Ispitali su svjedoka", 2, "svjedòka"), ("Kad me urednik ovog portala upita da izaberem pjesmu", 5, "ùpita"),
        ("Novinarov tekst", 0, "nȍvinarov"), ("Svjedokova izjava", 0, "svjedòkova"), ("Naučnikov rad", 0, "náučnikov"),
        // The present and the command of dopustiti
        ("Ne mogu to da dopustim", 4, "dòpustim"), ("Ako dopustite", 1, "dòpustite"),
        ("Ako mi dopustite da objasnim", 2, "dòpustite"), ("Molim vas da to ne dopustite", 5, "dòpustite"),
        ("Dopustite li mi pitanje", 0, "dòpustite"), ("Kad dopustite pristup", 1, "dòpustite"),
        ("Dopustite da pomognem", 0, "dopùstite"), ("Ne dopustite da vas prevare", 1, "dopùstite"),
        ("Molimo dopustite pristup kameri", 1, "dopùstite"), ("Dopustite nam da pomognemo", 0, "dopùstite"),
        ("Dopustimo im da odu", 0, "dopùstimo"), ("Ako dopustimo da odu", 1, "dòpustimo"),
        ("Dopusti pristup", 0, "dopùsti"), ("Ne dopusti da te prevare", 1, "dopùsti"),
        ("Ako vrijeme dopusti", 2, "dòpusti"), ("Oni to ne dopuste", 3, "dòpuste"),
        // zatvorenici, the men and the woman's dative; osudi the command
        ("Zatvorenici su pobjegli", 0, "zatvoreníci"), ("Svi zatvorenici", 1, "zatvoreníci"),
        ("O zatvorenici se malo zna", 1, "zatvorènici"), ("Zatvorenici je pozlilo", 0, "zatvorènici"),
        ("Osudi nasilje", 0, "osúdi"),
        // An independent review of the first version and new sentences
        ("Upita ima li još kruha", 0, "ùpita"), ("Upita ga ima li djece", 0, "ùpita"),
        ("Upita nas ima li mjesta u autu", 0, "ùpita"), ("Upita koliko ima do Zagreba", 0, "ùpita"),
        ("Upita je li bilo problema na putu", 0, "ùpita"), ("Upita može li dobiti više vremena", 0, "ùpita"),
        ("Marija ga upita ima li novaca", 2, "ùpita"), ("On upita ima li još slobodnih mjesta", 1, "ùpita"),
        ("Profesor upita studenta zašto kasni", 1, "ùpita"), ("Ravnatelj upita roditelje zašto kasne", 1, "ùpita"),
        ("Trener upita igrača može li nastaviti", 1, "ùpita"), ("Predsjednik upita ministra što misli", 1, "ùpita"),
        ("Sutkinja upita svjedoka je li sve razumio", 1, "ùpita"),
        ("Stariji gospodin upita koliko košta karta", 2, "ùpita"),
        ("Prodavačica upita treba li mi vrećica", 1, "ùpita"), ("Vozač upita kamo idemo", 1, "ùpita"),
        ("Od vas smo dobili puno upita kada počinju prijave", 5, "ùpita"),
        ("Primili smo vas i vašeg upita se sjećamo", 5, "ùpita"), ("Bilo je i upita kako se učlaniti", 3, "ùpita"),
        ("Upita smo dobili na stotine", 0, "ùpita"), ("Upita dolazi sa svih strana", 0, "ùpita"),
        ("Izabela je krila tajnu", 2, "krȉla"), ("Pčela se krila u cvijetu", 2, "krȉla"),
        ("Je li majka krila istinu", 3, "krȉla"), ("Nije ona krila istinu", 2, "krȉla"),
        ("Nisu znali što je Marija krila u podrumu", 5, "krȉla"), ("Godinama je tvrtka krila gubitke", 3, "krȉla"),
        ("Godinama je obitelj krila tajnu", 3, "krȉla"), ("Uprava je od dioničara krila gubitke", 4, "krȉla"),
        ("Uprava je od radnika krila gubitke", 4, "krȉla"), ("Zašto si od mene krila istinu", 4, "krȉla"),
        ("Zašto si od mene to krila", 5, "krȉla"), ("Nisam od tebe krila ništa", 3, "krȉla"),
        ("Nisam od nikoga krila", 3, "krȉla"), ("Pogledala me i krila suze", 3, "krȉla"),
        ("Mahnula je i krila su zablistala", 3, "kríla"), ("Krila se u sobi i čitala", 0, "krȉla"),
        ("Zatvori i logore i ostalo", 0, "zatvòri"), ("Raspon krila je velik", 1, "kríla"),
        ("Marko je znao da je Ana krila istinu", 6, "krȉla"),
        ("Krila se prže na ulju dok ne postanu hrskava", 0, "kríla"), ("Tvoja bi krila bila veća", 2, "kríla"),
        ("Igrač krila je ozlijeđen", 1, "kríla"), ("Ispod krila je motor", 1, "kríla"),
        ("Iznad krila je antena", 1, "kríla"), ("Duljina krila je dva metra", 1, "kríla"),
        ("Oblik krila je važan", 1, "kríla"), ("Vrh krila je oštećen", 1, "kríla"),
        ("Dio krila nije pronađen", 1, "kríla"), ("Težina krila nije velika", 1, "kríla"),
        ("Boja krila je plava", 1, "kríla"), ("Pojeo bih krila", 2, "kríla"), ("Krila bih se cijeli život", 0, "krȉla"),
        ("Krila ga je u podrumu", 0, "krȉla"), ("Krila ih je od policije", 0, "krȉla"),
        ("Krila mu je istinu", 0, "krȉla"), ("Krila joj je istinu", 0, "krȉla"),
        ("Majka je od djece krila bolest", 4, "krȉla"), ("Zatvori ili bolnicu ili školu", 0, "zatvòri"),
        ("Zatvori će se sami", 0, "zatvòri"), ("Zatvori se pune", 0, "zátvori"),
        ("Zatvori u Hrvatskoj su prepuni", 0, "zátvori"), ("Zatvori diljem Europe su pretrpani", 0, "zátvori"),
        ("Zatvori bi trebali biti prazni", 0, "zátvori"), ("Zatvori moraju biti sigurni", 0, "zátvori"),
        ("Puni zatvori i prazne škole", 1, "zátvori"), ("Najgori zatvori na svijetu", 1, "zátvori"),
        ("Takvi zatvori ne postoje", 1, "zátvori"), ("Prije lista je bila duga", 1, "lista"),
        ("Poslije lista će biti kraća", 1, "lista"), ("Oko lista je puno prijepora", 1, "lista"),
        ("Na vrhu lista piše ime", 2, "lȋsta"), ("Na kraju lista", 2, "lȋsta"), ("Na početku lista", 2, "lȋsta"),
        ("Na dnu lista", 2, "lȋsta"), ("Preimenovanje lista", 1, "lȋsta"), ("Rub lista", 1, "lȋsta"),
        ("Na jednom listu", 2, "lístu"), ("Na listu papira", 1, "lístu"), ("Prekrijte listom celofana", 1, "lȋstom"),
        ("Umotano u list vinove loze ili listom kelja", 6, "lȋstom"),
        ("Zbog velikog broja upita vas molimo za strpljenje", 3, "ùpita"),
        ("Nakon slanja upita vas kontaktira naš agent", 2, "ùpita"),
        ("Putem upita nas možete kontaktirati u svako doba", 1, "ùpita"),
        ("Temeljem upita vas obavještavamo o cijeni", 1, "ùpita"),
        ("Kontaktirajte nas i navedite broj upita da vam pomognemo", 5, "ùpita"),
        ("Ispišite obrazac te naslov upita da ga pročitamo", 4, "ùpita"), ("Stiglo je nešto upita za stan", 3, "ùpita"),
        ("Sjećam se upita koji je stigao jučer", 2, "ùpita"), ("Bilo je opet upita novinara", 3, "ùpita"),
        ("Zbog Marka upita ima više", 2, "ùpita"), ("Nakon toga lista nestane", 2, "lista"),
        ("Po njih žena dolazi u pet", 2, "žèna"), ("Previše žena", 1, "žéna"), ("Premalo žena", 1, "žéna"),
        ("Tisuću žena", 1, "žéna"), ("Tisuće žena", 1, "žéna"), ("Većina žena", 1, "žéna"), ("Udruga žena", 1, "žéna"),
        ("O osuđenici se malo zna", 1, "osuđènici"), ("Prema osuđenici nisu bili blagi", 1, "osuđènici"),
        ("Osuđenici je dodijeljen odvjetnik", 0, "osuđènici"), ("Imamo mnogo upita za ovaj stan", 2, "ùpita"),
        ("Zatvori kartice", 0, "zatvòri"), ("Zatvori karticu", 0, "zatvòri"), ("Žena kuha", 0, "žèna"),
        ("Osuđenici u Remetincu štrajkaju", 0, "osuđeníci"),
    ];
    // The same with ekavian and Serbian words
    #[rustfmt::skip]
    let ekavian: &[(&str, u16, &str)] = &[
        ("Dete je krilo igračku", 2, "krȉlo"), ("Preduzeće je krilo gubitke", 2, "krȉlo"), ("Šta se krilo iza vrata", 2, "krȉlo"),
        ("Šta je Ana krila", 3, "krȉla"), ("Cela porodica je krila istinu", 3, "krȉla"), ("Krila se na belom svetu", 0, "krȉla"),
        ("Bela krila", 1, "kríla"), ("Donela je batake i krila", 4, "kríla"), ("Levo krilo zgrade", 1, "krílo"),
        ("Neko upita gde je izlaz", 1, "ùpita"), ("Dete upita majku šta je to", 1, "ùpita"), ("Upita ga gde živi", 0, "ùpita"),
        ("Posle upita javiće vam se agent", 1, "ùpita"), ("Stiglo je na hiljade upita", 4, "ùpita"),
        ("Istorija upita", 1, "ùpita"), ("Hiljadu žena", 1, "žéna"), ("Udruženje žena", 1, "žéna"), ("Pet svedoka", 1, "svedóka"),
        ("Doveli su svedoka", 2, "svedòka"), ("Ako mi dopustite da objasnim", 2, "dòpustite"),
        ("U Večernjem listu piše", 2, "lístu"), ("Zatvori u Srbiji su puni", 0, "zátvori"), ("Na trećem katu", 2, "kátu"),
        ("U braku su deset godina", 1, "bráku"), ("Teta Kata je bolesna", 1, "Káta"),
        ("Gde se krilo blago", 2, "krȉlo"), ("Pet tisuća žena", 2, "žéna"), ("Pet hiljada žena", 2, "žéna"), ("Program zaštite svedoka", 2, "svedóka"), ("Zaštita svjedoka", 1, "svjedóka"),
        // the present in -i and the command
        ("Virus uzroči bolest", 1, "ùzroči"), ("Uzroči", 0, "uzròči"), ("Ona zamrači sobu", 1, "zàmrači"),
        ("Zamrači sobu", 0, "zamráči"), ("Samo zamrači sobu", 1, "zamráči"), ("Kad oblak pomrači nebo", 2, "pòmrači"),
        ("Isključi svjetlo i zamrači sobu", 3, "zamráči"), ("Kad se ustali", 2, "ùstali"),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases.iter().chain(ekavian) {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(stress_of(&read(&frontend, text), word), wanted, "{language:?}: {text}");
        }
    }
}

/// The accent queue of 2026-12-22 (ISSUES.md I-79) inside a clause: kraj the
/// noun krȃj and the preposition krȁj, nȃs after a preposition and the clitic
/// nas, the store Nȃma and the pronoun nȁma, máčku of mačak and mȁčku of
/// mačka, pròvodi for a good time and provòdi otherwise; and the lines of the
/// queue that were already read as marked (Sad, Novi Sad, festival).
#[test]
fn readings_by_context_of_the_accent_queue_of_2026_12_22() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        // the queue's own sentences
        ("Bila sam u robnoj kući Nami", 5, "Nȃmi"), ("Nama ima sve što ti treba", 0, "Nȃma"),
        ("Ne igraj se sa nama", 4, "nȁma"), ("Ostani s nama", 2, "nȁma"), ("Nikom nije kao nama", 3, "nȁma"),
        ("Dao sam komad mesa jednom lijepom crnom mačku", 7, "máčku"), ("Možeš to objesiti mačku pod rep", 3, "máčku"),
        ("Mom mačku smo dali ime Jura", 1, "máčku"), ("Pošao sam kupiti pijesak svome mačku", 5, "máčku"),
        ("Došao je kraj", 2, "krȃj"), ("Ovo je kraj priče", 2, "krȃj"), ("Našoj vezi je kraj", 3, "krȃj"),
        ("Sve što je lijepo ima kraj", 5, "krȃj"), ("Svaki kraj je tužan", 1, "krȃj"),
        ("Mogu li sjesti kraj tebe", 3, "krȁj"), ("Bio sam kraj njegove bolesničke postelje", 2, "krȁj"),
        ("On ne može sjesti kraj nas", 4, "krȁj"),
        ("Ovo ne bi nikad uspjelo bez nas", 6, "nȃs"), ("Ja živim i radim za nas", 5, "nȃs"),
        ("Neka ostane kraj nas", 2, "krȁj"), ("Neka ostane kraj nas", 3, "nȃs"), ("Ja sam za nas", 3, "nȃs"),
        ("Išao sam u Novi Sad", 4, "Sȃd"), ("Bio sam u Novom Sadu", 4, "Sádu"), ("Vratio sam se iz Novog Sada", 5, "Sáda"),
        ("Sad će doći", 0, "sȁd"), ("Sad želim jesti", 0, "sȁd"), ("Bilo je bolje prije nego što je sad", 7, "sȁd"),
        ("Sada ćemo učiti jednu novu pjesmu", 0, "sàda"), ("Neka ostane ovako za sada", 4, "sàda"),
        ("Nikad nije bilo ovako do sada", 5, "sàda"), ("Od sada ćemo raditi ovako", 1, "sàda"),
        ("Dobro se provodi", 2, "pròvodi"), ("Dobro sam se provodio", 3, "pròvodio"),
        ("Ovaj plan se upravo provodi", 4, "provòdi"), ("On me provodi kroz situaciju", 2, "provòdi"),
        ("Idem na sprovod", 2, "spróvod"), ("Naručio sam cvijeće za sprovod", 4, "spróvod"),
        // the queue's words in sentences of their own
        ("Ako mi uskrate pravo", 2, "uskráte"), ("Lijepo smo proveli dan", 2, "pròveli"),
        ("Snježilo je cijelu noć", 0, "snjéžilo"), ("Nedostaje mi tvoja pažnja", 0, "nedòstaje"),
        ("Nedostaje mi tvoja pažnja", 3, "pážnja"), ("Na festivalu je bilo lijepo", 1, "festiválu"),
        ("Ovo je najbolji festival", 3, "festìval"),
        // the signs of each reading, and their other side
        ("Kupila sam to u Nami", 4, "Nȃmi"), ("Idem u Namu", 2, "Nȃmu"), ("Nama je drago", 0, "nȁma"),
        ("Nama treba odmor", 0, "nȁma"), ("Hranu je dala svom mačku", 4, "máčku"),
        ("Pričali smo o crnom mačku", 4, "máčku"), ("Stao je kraj vrata", 2, "krȁj"),
        ("Redakcija je smještena u Voloderu kraj Kutine", 5, "krȁj"), ("Bio je to kraj sezone", 3, "krȃj"),
        ("Čeka nas kraj", 2, "krȃj"), ("No kraj nas je pogodio", 1, "krȃj"), ("Kod nas je lijepo", 1, "nȃs"), ("Ona se lijepo provodi", 3, "pròvodi"),
        ("Ona provodi vrijeme s djecom", 1, "provòdi"), ("Projekt se dobro provodi", 3, "provòdi"),
        ("Vlada provodi reforme", 1, "provòdi"), ("A vrijeme je najradije provodio s prijateljima", 4, "provòdio"),
        ("Provodi više vremena s djecom", 0, "provòdi"),
        // the review of the round: the noun kraj as a subject, a predicate,
        // after a preposition or "sam" the adjective, in title case; the
        // preposition after the verb, in the first person, before a name
        ("Prošao je kraj godine", 2, "krȃj"), ("Gdje se nalazi kraj kabela", 3, "krȃj"),
        ("Ostao je kraj filma za sutra", 2, "krȃj"), ("Bio je sam kraj sezone", 3, "krȃj"),
        ("To je kraj njega kao političara", 2, "krȃj"), ("Ovo je kraj nje", 2, "krȃj"),
        ("Kraj nas je sjedio stranac", 0, "krȁj"), ("Kraj nas je sjedio stranac", 1, "nȃs"),
        ("Ostali su kraj nas", 2, "krȁj"), ("Ostali su kraj nas", 3, "nȃs"), ("Pas spava kraj kreveta", 2, "krȁj"),
        ("Prolazili smo kraj crkve", 2, "krȁj"), ("Prođi kraj škole", 1, "krȁj"), ("Nalazi se kraj Splita", 2, "krȁj"),
        ("Kraj tebe sam sretan", 0, "krȁj"), ("Kraj puta je stajao čovjek", 0, "krȁj"),
        ("Šetali smo kraj rijeke", 2, "krȁj"), ("Sahranjen je kraj oca", 2, "krȁj"), ("Sjedi krȁj nas", 2, "nȃs"),
        ("Između nas nema tajni", 1, "nȃs"), ("To će biti dobro za sve nas", 6, "nȃs"),
        // Nama after a preposition and in title case is the pronoun
        ("O Nama", 1, "nȁma"), ("Kontakt O Nama", 2, "nȁma"), ("Pošalji Nama poruku", 1, "nȁma"),
        ("Pomozite Nama", 1, "nȁma"), ("Nama je zatvorena", 0, "nȁma"), ("NAMA JE DRAGO", 0, "nȁma"),
        // the tomcat after prema, a determiner of the masculine, or na with one
        ("Pas je potrčao prema mačku", 4, "máčku"), ("Daj mlijeko našem mačku", 3, "máčku"),
        ("Svakom mačku treba ljubav", 1, "máčku"), ("Na tom mačku ima buha", 2, "máčku"), ("Kojem mačku", 1, "máčku"),
        // a good time with a person, a place, an adverb after the verb; the
        // work done with a subject after the verb
        ("Mama se dobro provodi", 3, "pròvodi"), ("Na moru se lijepo provodi", 4, "pròvodi"),
        ("Provodi se odlično", 0, "pròvodi"), ("Nadam se da se dobro provodi", 5, "pròvodi"),
        ("Dobro sam se provodio u Beogradu", 3, "pròvodio"), ("Tek se sada dobro provodi", 4, "pròvodi"),
        ("Dobro se provodi kontrola kvalitete", 2, "provòdi"), ("Ovdje se lijepo provodi vrijeme", 3, "provòdi"),
        ("Policija provodi istragu", 1, "provòdi"), ("Mjera se dobro provodi", 3, "provòdi"),
        ("Provodi se ažuriranje", 0, "provòdi"), ("Gdje se provodi istraga", 2, "provòdi"),
    ];
    // Short on the first syllable: the accusative of mačka, the cases of the
    // noun kraj, the clitic nas, the name Snježana
    #[rustfmt::skip]
    let short: &[(&str, u16)] = &[
        ("Vidio sam jednu mačku", 3), ("Ja imam mačku za kućnog ljubimca", 2), ("Potom mačku nahrani", 1),
        ("Uglavnom mačku hranim ja", 1), ("Rukom mačku pomiluj", 1),
        ("Na kraju svi patimo", 1), ("Na kraju slušamo novu pjesmu", 1), ("Šećer na kraju", 2),
        ("U mom kraju svi me znaju", 2), ("Hvali more drž se kraja", 4), ("Nema raja bez rodnoga kraja", 4),
        ("Ova pjesma nema ni početka niti kraja", 6), ("Nova cesta bi trebala biti izgrađena krajem godine", 6),
        ("On će nas uništiti", 2), ("Nemoj nas prevariti", 1), ("Možeš nas posjetiti", 1),
        ("Što nas čeka u ovom danu", 1), ("No kraj nas je pogodio", 2), ("Snježana je došla", 0),
        ("Bilo nas je pet", 1),
        // the review of the round: a feminine instrumental, "once", a pronoun,
        // o with the accusative, a tail without objesiti
        ("Još jednom mačku pomiluj", 2), ("Kome mačku prodaješ", 1), ("Jednom rukom mačku drži", 2),
        ("Tom četkom mačku češljaj", 2), ("Svakom prilikom mačku mazi", 2), ("Spotaknuo sam se o mačku", 4),
        ("Udario je glavom o mačku", 4), ("Uhvatio je mačku za rep", 2), ("Prema tome mačku ostavljamo", 2),
        ("Unatoč tome mačku volim", 2),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(stress_of(&read(&frontend, text), word), wanted, "{language:?} {text}");
        }
        for &(text, word) in short {
            let stress = stress_of(&read(&frontend, text), word);
            assert!(matches!(stress[..], [(0, _, false)]), "{language:?} {text}: {stress:?}");
        }
        // nas at the head of a clause and in "i nas" at its end, short
        for (text, word) in [("Nas zanima vaše mišljenje", 0), ("Nas dvoje idemo kući", 0), ("Pozvali su i nas", 3)]
        {
            let nas = stress_of(&read(&frontend, text), word);
            assert!(matches!(nas[..], [(0, _, false)]), "{language:?} {text}: {nas:?}");
        }
        // the noun after a preposition, long; Bosnian moves its falling accent
        // onto the preposition, nà krāj, as before
        // (Idi Na Kraj Dokumenta: title case is no pair of names)
        for text in ["Sjedni na kraj klupe", "Idi Na Kraj Dokumenta"] {
            let after_na = word_nuclei(&read(&frontend, text), 2);
            assert!(after_na.first().is_some_and(|vowel| vowel.is_long), "{language:?} {text}");
        }
        // vas goes with nas since the queue of 25 December
        let vas = stress_of(&read(&frontend, "Ja sam za vas"), 3);
        assert!(matches!(vas[..], [(0, _, true)]), "{language:?}: {vas:?}");
        // An accent written in the text wins
        let written = stress_of(&read(&frontend, "Bila sam u Nȁmi"), 3);
        assert!(matches!(written[..], [(0, _, false)]), "{language:?}: {written:?}");
    }
}

/// A change of style (SSML's `<emphasis>`, a voice tag) in front of a word
/// changes nothing about how the words are read: the sentence is read whole,
/// so a preposition is no lone letter, a clitic leans on its word, and a word
/// told by its neighbours has them. Every text of the golden corpus, with a
/// mark between every two words, in every language.
#[test]
fn a_change_of_style_leaves_the_reading_alone() {
    let corpus = include_str!("../../../tests/golden/corpus.jsonl");
    let texts: Vec<String> = corpus.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let plain = |utt: &Utterance| -> Vec<Phone> { utt.phones.iter().map(|p| Phone { style: 0, ..*p }).collect() };
    for language in Language::ALL {
        let frontend = Frontend::new(language);
        let mut compared = 0;
        for text in &texts {
            // Without digits, which the number reader has made words of
            for clause in crate::text::clauses::split_clauses(&chars(text)) {
                let words = clause.text.iter().collect::<String>();
                let words: Vec<&str> = words.split(' ').filter(|word| !word.is_empty()).collect();
                if words.len() < 2 || clause.text.iter().any(char::is_ascii_digit) {
                    continue;
                }
                for letter_sounds in [false, true] {
                    let whole = frontend.process(&chars(&words.join(" ")), clause.punct, letter_sounds);
                    let marked = frontend.process(&chars(&words.join(" \u{FDD5} ")), clause.punct, letter_sounds);
                    assert_eq!(plain(&marked), plain(&whole), "{language:?}: {words:?}");
                    let styles: Vec<u16> = marked.phones.iter().map(|phone| phone.style).collect();
                    assert!(styles.is_sorted(), "{language:?}: {words:?}: {styles:?}");
                    compared += 1;
                }
            }
        }
        assert!(compared > 500, "{language:?}: {compared}");
    }
}

/// The phones of a clause with a bar where the user's pause between words
/// stands.
fn with_pauses(frontend: &Frontend, text: &str, letter_sounds: bool) -> String {
    let utterance = frontend.read(&chars(text), Punctuation::Period, letter_sounds, true);
    let mut out = String::new();
    let mut begin = 0;
    for i in 1..=utterance.phones.len() {
        if i == utterance.phones.len() || utterance.phones[i].word_pause {
            let word = Utterance { phones: utterance.phones[begin..i].to_vec(), ..Utterance::default() };
            if begin > 0 {
                out.push_str(" | ");
            }
            out.push_str(&phones_of(&word).replace(['\'', ':'], ""));
            begin = i;
        }
    }
    out
}

/// The pause between words stands before every word written apart, but not
/// after a preposition without a vowel nor inside what is written as one
#[test]
fn the_pause_between_words_stands_between_written_words() {
    use crate::text::marks::{LETTER_CODE_MARK, MINOR_BREAK_MARK};
    let cases: &[(Language, &str, &str)] = &[
        (Language::Croatian, "Vidio sam ga u gradu", "vidio | sam | ga | u | gradu"),
        // A word before a pause keeps its own sounds: nothing merges with or
        // takes the voicing of the next one, as in bezuba, izgrada
        (Language::Croatian, "bez zuba, od toga", "bez | zuba | od | toga"),
        (Language::Croatian, "Ne znam", "ne | znam"),
        // s and k cannot be said alone, and they lean on their word as ever
        (Language::Croatian, "s Petrom k bratu s bratom", "s petrom | g bratu | z bratom"),
        // One word on paper: an abbreviation, inner capitals, a hyphen, a
        // designation with its number, tiflo-
        (Language::Croatian, "moj USB radi", "moj | u es be | radi"),
        (Language::Croatian, "virus s.a.r.s. širi", "virus | es a er es | širi"),
        (Language::Croatian, "dva USB PDF", "dva | u es be | pe de ef"),
        (Language::Croatian, "novi ElevenLabs glas", "novi | eleven laps | glas"),
        (Language::Croatian, "auto-put - most", "auto put | most"),
        (Language::Croatian, "dobar tiflotehničar", "dobar | tiflotehničar"),
        (Language::Serbian, "Видео сам га са Петром", "video | sam | ga | sa | petrom"),
        (Language::Bosnian, "iz sela k nama", "iz | sela | k nama"),
        // A preposition before a pause ends as any word does there (Slovenski
        // pravopis 2001, § 650: devoiced before a pause)
        (Language::Slovenian, "iz sela od orača", "is | sela | ot | orača"),
        (Language::Slovenian, "v mestu z bratom h Petru", "u mestu | z bratom | h petru"),
        // One word on paper, three in the reading
        (Language::Slovenian, "imam enaindvajset let", "imam | enaindvajset | let"),
    ];
    let plain = |text: String| text.replace(['E', 'é'], "e").replace(['O', 'ó'], "o");
    for &(language, text, wanted) in cases {
        let frontend = Frontend::new(language);
        assert_eq!(plain(with_pauses(&frontend, text, true)), wanted, "{language:?}: {text}");
    }
    let croatian = Frontend::new(Language::Croatian);
    let code = format!("list A{LETTER_CODE_MARK} sedamnaest piše");
    assert_eq!(with_pauses(&croatian, &code, false), "list | a sedamnaest | piše");
    // The short pause of a clock time is between two words too
    let time = format!("u dvanaest {MINOR_BREAK_MARK} trideset sati");
    assert_eq!(with_pauses(&croatian, &time, false), "u | dvanaest | trideset | sati");
    let parts = split_at_breaks(&croatian.read(&chars(&time), Punctuation::Period, false, true));
    assert_eq!(parts.len(), 2);
    assert!(parts[0].word_pause_after && !parts[1].word_pause_after);
    assert!(!parts[1].phones[0].word_pause);
}

/// Without the setting no word is marked and nothing else changes; with it
/// every word has the stress, the length and the melody it had.
#[test]
fn the_pause_between_words_changes_no_accent() {
    let corpus = include_str!("../../../tests/golden/corpus.jsonl");
    let texts: Vec<String> = corpus.lines().map(|line| serde_json::from_str(line).unwrap()).collect();
    let nuclei = |utt: &Utterance| -> Vec<(bool, bool, Accent, u8)> {
        let vowels = utt.phones.iter().filter(|p| p.nucleus);
        vowels.map(|p| (p.stressed, p.is_long, p.accent, p.prominence)).collect()
    };
    for language in Language::ALL {
        let frontend = Frontend::new(language);
        for text in &texts {
            for clause in crate::text::clauses::split_clauses(&chars(text)) {
                let without = frontend.process(&clause.text, clause.punct, false);
                let with = frontend.read(&clause.text, clause.punct, false, true);
                assert!(without.phones.iter().all(|phone| !phone.word_pause));
                assert_eq!(nuclei(&with), nuclei(&without), "{language:?}: {text}");
                assert_eq!((with.kind, with.syllable_count), (without.kind, without.syllable_count));
                assert!(with.phones.first().is_none_or(|phone| !phone.word_pause), "{language:?}: {text}");
            }
        }
    }
}

/// The words of a clause as the phones between two of the user's pauses.
fn words_between_pauses(language: Language, text: &str) -> Vec<Vec<Ph>> {
    let utterance = Frontend::new(language).read(&chars(text), Punctuation::Period, false, true);
    let mut words: Vec<Vec<Ph>> = vec![Vec::new()];
    for phone in &utterance.phones {
        if phone.word_pause {
            words.push(Vec::new());
        }
        words.last_mut().unwrap().push(phone.ph);
    }
    words
}

/// The same pause in the languages with a front end of their own: a word next
/// to a pause has the sounds it has alone, and what is written as one, or
/// cannot be said alone, stays whole.
#[test]
fn the_pause_between_words_in_polish_spanish_and_english() {
    use crate::text::marks::LETTER_CODE_MARK;
    let cases: &[(Language, String, usize)] = &[
        (Language::Polish, "Widzę ten dom".into(), 3),
        // w and z cannot be said alone, od can
        (Language::Polish, "Mieszkam w domu z bratem".into(), 3),
        (Language::Polish, "chleb od brata".into(), 3),
        (Language::Polish, "mój USB działa".into(), 3),
        (Language::Spanish, "los amigos de Ana".into(), 4),
        (Language::Spanish, "un curso teórico-práctico".into(), 3),
        (Language::Spanish, "mi USB funciona".into(), 3),
        (Language::Spanish, format!("la celda B{LETTER_CODE_MARK} cinco"), 3),
        (Language::EnglishUs, "I asked for the red one".into(), 6),
        (Language::EnglishUs, "the state-of-the-art phone".into(), 3),
        (Language::EnglishUs, "my USB works".into(), 3),
        (Language::EnglishGb, "far away".into(), 2),
        (Language::EnglishAu, "JavaScript files".into(), 2),
        // (the English mark stands before its letter)
        (Language::EnglishUs, format!("the {LETTER_CODE_MARK}U {LETTER_CODE_MARK}S army"), 3),
        (Language::EnglishUs, format!("cell {LETTER_CODE_MARK}A seventeen"), 2),
    ];
    for (language, text, count) in cases {
        let words = words_between_pauses(*language, text);
        assert_eq!(words.len(), *count, "{language:?}: {text}: {words:?}");
        assert!(words.iter().all(|word| !word.is_empty()), "{language:?}: {text}: {words:?}");
    }
    // Nothing passes from one word to the next over a pause: the voicing of
    // Polish, the Spanish d between vowels, the English linking r
    for (language, text) in [
        (Language::Polish, "chleb od brata"),
        (Language::Polish, "jak dobrze"),
        (Language::Spanish, "la duda"),
        (Language::Spanish, "los dedos"),
        (Language::EnglishGb, "far away"),
        (Language::EnglishUs, "get up"),
    ] {
        let apart = words_between_pauses(language, text);
        let alone: Vec<Vec<Ph>> = text.split(' ').map(|word| words_between_pauses(language, word).concat()).collect();
        assert_eq!(apart, alone, "{language:?}: {text}");
    }
}

/// A letter without a reading of its own split a name in two, "erdo an"
/// (ISSUES.md I-130); so did a combining mark the engine does not know.
#[test]
fn letters_of_other_languages_leave_a_name_one_word() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let frontend = Frontend::new(language);
        let phones = |text: &str| read(&frontend, text).phones.iter().map(|p| (p.ph, p.word)).collect::<Vec<_>>();
        for (text, same) in [
            ("Erdoğan", "Erdogan"),
            ("Şahin", "Šahin"),
            ("Brașov", "Brašov"),
            ("Constanța", "Constanca"),
            ("Wałęsa", "Walensa"),
            ("Nguyễn", "Nguyen"),
            ("Чайковский", "Čajkovskij"),
            ("Юрий", "Jurij"),
            ("Əliyev", "Eliyev"),
            // Not in any table: left out
            ("Kaɸtan", "Katan"),
            ("ko\u{323}sa", "kosa"),
        ] {
            assert_eq!(phones(text), phones(same), "{language:?} {text}");
        }
        // A sign with a name, and a mark that is no letter, still end a word
        assert_eq!(phones("sol→mast").last().map(|p| p.1), phones("sol mast").last().map(|p| p.1), "{language:?}");
    }
}

/// The words formed from dijeta (ISSUES.md I-141), after HJP and, for dijetni,
/// Školski rječnik; dijete, the child, keeps the one syllable of its jat.
#[test]
fn the_words_formed_from_dijeta_keep_their_accents() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for marked in [
            "dijéta",
            "dȉjetalan",
            "dȉjetalna",
            "dȉjetalnog",
            "dȉjetalnim",
            "dȉjetni",
            "dȉjetnih",
            "dijetètičar",
            "dijetètičara",
            "dijetètičarka",
            "dijetètičarkama",
            "dijetètika",
            "dijètetski",
            "dijètetskog",
        ] {
            let plain: String = marked.chars().map(unmarked).filter(|&c| c != '\u{300}').collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            assert_eq!(stress_of(&read(&frontend, &plain), 0), wanted, "{language:?}: {plain}");
        }
        assert_eq!(nuclei(&read(&frontend, "dijete")).len(), 2, "{language:?}");
    }
}

/// The accent queue of 25 December 2026 (ISSUES.md I-171): the maintainer's
/// Croatian list, in the forms of each word and of the words formed from it,
/// to hold in Serbian and Bosnian too, with the ekavian spellings.
#[test]
fn the_accent_queue_of_2026_12_25() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "tórba", "tórbu", "tórbama", "tòrbica", "tòrbicu", "tòrbicama", "tòrbar", "torbára", "torbáre", "torbárima",
        "obítelj", "obítelju", "obíteljima", "obíteljska", "obíteljskom", "obíteljskima", "trȃg", "trȃgom", "trágu",
        "trȁgovi", "trȁgove", "trȁgovima", "olimpijáda", "olimpijádu", "olimpijádama", "olìmpijska", "olìmpijskom",
        "olìmpijskima", "báka", "báku", "bákama", "bákica", "bákicu", "bákicama", "bákin", "bákinoga", "bákinima",
        "sȗd", "súda", "súdovi", "súdovima", "súdnica", "súdnicu", "súdnicama", "súdnička", "súdničkom", "súdničkima",
        "sùdska", "sùdskom", "sùdskima", "sȕdbena", "sȕdbenom", "sȕdbenima", "súdac", "súca", "súci", "súcima",
        "súdca", "súdci", "súdcima", "sȗče", "sȗdče", "sȗdaca", "sùtkinja", "sùtkinju", "sùtkinjama", "súditi",
        "súdilo", "súdile", "sȗdim", "sȗdi", "sȗde", "sȗđen", "sȗđenoga", "sȗđenima", "súđenje", "súđenju",
        "súđenjima", "kafàna", "kafànu", "kafànama", "kavàna", "kavànu", "kavànama", "kàvanska", "kàvanskom",
        "kàvanskima", "kàfanska", "kàfanskom", "kàfanskima", "učìniti", "učìnilo", "učìnite", "ùčinim", "ùčine",
        "ùčinjen", "ùčinjenoga", "ùčinjenima", "ùčinak", "ùčinka", "ùčinkom", "ùčinke", "ùčinci", "ùčincima",
        "ùčinaka", "učinkòvit", "učinkòvitoga", "učinkòvitima", "načìniti", "načìnilo", "načìnite", "nàčinim",
        "nàčiniš", "nàčinjen", "nàčinjenoga", "nàčinjenima", "prevarànt", "prevaràntom", "prevaràntima",
        "prevarànata", "prevaràntica", "prevarànticu", "prevarànticama", "prevaràntska", "prevaràntskom",
        "prevaràntskima", "Dávid", "Dávidu", "Dávidom", "Mújo", "Múju", "Múje", "lúka", "lúkama", "lȗku", "lúci",
        "názivnik", "názivniku", "názivnike", "názivnici", "názivnicima", "názivniče", "škȏla", "škȏlu", "škȏlama",
        "škȏlica", "škȏlicu", "škȏlicama", "škòlska", "škòlskom", "škòlskima", "školárac", "školárca", "školárci",
        "školárcima", "škòlarka", "škòlarku", "škòlarkama", "škòlstvo", "škòlstvu", "škòlstvom", "školàrina",
        "školàrinu", "školàrinama", "škȍlovati", "škȍlovali", "sáma", "sámom", "sámima", "samòća", "samòću",
        "samòćama", "vrísnuti", "vrísnulo", "vrísnuvši", "vrísni", "vrísnite", "vrȋsnem", "vrȋsnemo", "vrȋsnu",
        "vrȉsak", "vrȋska", "vrȋskom", "vrȉskovi", "vrȉskove", "vrȉskovima", "vríštati", "vríštalo", "vríštale",
        "vríštim", "vríštimo", "vríšteći", "vríštanje", "vríštanju", "vríštanjem", "bosánac", "bosánca", "bosánci",
        "bosáncima", "bosánaca", "bȍsanče", "bòsanka", "bòsanku", "bòsankama", "šíšati", "šíšali", "šíšaju", "šȋšam",
        "šȋšate", "šȋšajte", "šȋšan", "šȋšanoga", "šȋšanima", "šíšanje", "šíšanju", "šíšanjima", "ošíšati", "ošíšali",
        "ošíšaju", "òšišam", "òšišate", "òšišajte", "òšišan", "òšišanoga", "òšišanima", "milijárda", "milijárdu",
        "milijárdama", "milijàrder", "milijardéra", "milijardére", "milijardérima", "milijúna", "milijúne",
        "milijúnima", "milìjun", "spási", "spásilo", "spásite", "spȃsim", "spȃsimo", "spȃse", "spȃšen", "spȃšenoga",
        "spȃšenima", "spȃs", "spȃsu", "spȃsom", "spàsitelj", "spàsiteljem", "spàsiteljima", "spàsilac", "spàsioca",
        "spàsioci", "spàsiocima", "spàsilaca", "spasònosan", "spasònosna", "spasònosnom", "spasònosnima", "srȃm",
        "srȃmu", "srȃmom", "srámiti", "srámilo", "srámite", "srámim", "srámi", "sráme", "sramòta", "sramòtu",
        "sramòtama", "srȁmotan", "srȁmotna", "srȁmotnom", "srȁmotnima", "posrámiti", "posrámilo", "posrámile",
        "pòsramim", "pòsramimo", "pòsrame", "pòsramljen", "pòsramljenoga", "pòsramljenima", "finále", "finálem",
        "finálima", "polufinále", "polufinálem", "polufinálima", "finàlist", "finàlistom", "finàlistima",
        "polufinàlist", "polufinàlistom", "polufinàlistima", "fìnalna", "fìnalnom", "fìnalnima", "polufìnalna",
        "polufìnalnom", "polufìnalnima", "nìvo", "nivòa", "nivòi", "nivòima", "diplóma", "diplómu", "diplómama",
        "dìplomska", "dìplomskom", "dìplomskima", "diplomírati", "diplomírala", "diplomírali", "diplòmant",
        "diplòmantom", "diplòmantima", "diplòmat", "diplòmatom", "diplòmatima", "žirí", "žirìja", "žirìji",
        "žirìjima", "štédjeti", "štédiš", "štédjećete", "štédeti", "štédevši", "štédećete", "štéđenje", "štéđenju",
        "štéđenjem", "uštédjeti", "uštédio", "uštédjećete", "uštédeti", "uštédelo", "uštédeo", "ùštedim", "ùštedimo",
        "ùšteđen", "ùšteđenoga", "ùšteđenima", "ȕšteda", "ȕštedu", "ȕštedama", "ùštedi", "štèdljiv", "štèdljivoga",
        "štèdljivima", "štèdiša", "štèdišu", "štèdišama", "štedìonica", "štedìonicu", "štedìonicama", "štȇdna",
        "štȇdnom", "štȇdnima", "tàlent", "tàlentom", "tàlentima", "tàlenata", "zatvòriti", "zatvòrilo", "zatvòrite",
        "zàtvoren", "zàtvorenoga", "zàtvorenima", "zàtvorenost", "zàtvorenosti", "zàtvorenostima", "zàtvorenošću",
        "zatvorèniji", "zatvorènijem", "zatvorènijih", "investícija", "investíciju", "investícijama", "investícijska",
        "investícijskom", "investícijskima", "investítor", "investítorom", "investítorima", "investírati",
        "investíralo", "investírale", "bùdžet", "bùdžeta", "bùdžeti", "bùdžetima", "bùdžetska", "bùdžetskom",
        "bùdžetskima", "infrastruktúra", "infrastruktúru", "infrastruktúrama", "infrastrùkturna", "infrastrùkturnom",
        "infrastrùkturnima", "infrastrùkturan", "struktúra", "struktúru", "struktúrama", "strùkturna", "strùkturnom",
        "strùkturnima", "strùkturan", "konzumírati", "konzumíralo", "konzumíraju", "konzùmiram", "konzùmira",
        "konzùmirate", "konzùmiran", "konzùmiranoga", "konzùmiranima", "konzumíranje", "konzumíranju",
        "konzumíranjem", "kònzum", "kònzumom", "kònzumima", "konzumácija", "konzumáciju", "konzumácijama",
        "konzùment", "konzùmentom", "konzùmentima", "kȍnzumna", "kȍnzumnom", "kȍnzumnima", "institúcija",
        "institúciju", "institúcijama", "institúcijska", "institúcijskom", "institúcijskima", "distribúcija",
        "distribúciju", "distribúcijama", "distribúcijska", "distribúcijskom", "distribúcijskima", "distribùter",
        "distributéra", "distributére", "distributérima", "rȃst", "rȃstom", "rástu", "rástem", "ráste", "rástete",
        "rȃsti", "rȃstavši", "rásla", "rȃslo", "rȃsle", "rástući", "ràstuća", "ràstuću", "ràstućima", "òdrasti",
        "òdrastavši", "odrástem", "odrástemo", "odrástu", "òdrasla", "òdraslom", "òdraslima", "òdraslost",
        "odrástati", "odrástali", "odrástaju", "òdrastam", "òdrasta", "òdrastate", "odrástanje", "odrástanju",
        "odrástanjem", "nàrasti", "nàrastavši", "narástem", "narástemo", "narástu", "nàrasla", "nàrasli", "nàrasle",
        "ìzrasti", "ìzrastavši", "izrástem", "izrástemo", "izrástu", "ìzrasla", "ìzrasli", "ìzrasle", "pòrasti",
        "pòrastavši", "porástem", "poráste", "porástete", "pòrasla", "pòrasli", "pòrasle", "pȍrast", "pȍrastu",
        "pȍrastom", "ȕzrast", "ȕzrastom", "ȕzrastima", "prȉrast", "prȉrastu", "prȉrastom", "ùrasti", "ùrastavši",
        "urástem", "urástemo", "urástu", "ùrasla", "ùrasli", "ùrasle", "prèrasti", "prèrastavši", "prerástem",
        "prerástemo", "prerástu", "prèrasla", "prèrasli", "prèrasle", "òbrasti", "òbrastavši", "obrástem",
        "obrástemo", "obrástu", "òbrasla", "òbrasli", "òbrasle", "zàrasti", "zàrastavši", "zarástem", "zarástemo",
        "zarástu", "zàrasla", "zàrasli", "zàrasle", "dȃj", "dȃjte", "napústiti", "napústili", "napústivši",
        "nàpustim", "nàpuste", "nàpušten", "nàpuštenoga", "nàpuštenima", "napúštati", "napúštalo", "napúštaju",
        "nàpuštam", "nàpuštate", "nàpuštajte", "napúštanje", "napúštanju", "napúštanjem", "propústiti", "propústili",
        "propústivši", "pròpustim", "pròpušten", "pròpuštenoga", "pròpuštenima", "propúštati", "propúštalo",
        "propúštaju", "pròpuštam", "pròpuštamo", "pròpuštaj", "propúštanje", "propúštanju", "propúštanjem", "própust",
        "própustom", "própustima", "stáblo", "stáblu", "stáblima", "stabála", "zaòbići", "zaòbić", "zaòbiđem",
        "zaòbiđemo", "zaòbiđu", "zaobíđi", "zaobíđite", "zaobíđoh", "zaòbišao", "zaòbišli", "zaòbišavši", "zaòbiđen",
        "zaòbiđenoga", "zaòbiđenima", "zaobìlaziti", "zaobìlazila", "zaobìlazili", "òbići", "òbić", "òbiđem",
        "òbiđemo", "òbiđu", "obíđi", "obíđite", "obíđoh", "òbišao", "òbišli", "òbišavši", "òbiđen", "òbiđenoga",
        "òbiđenima", "obìlaziti", "obìlazila", "obìlazili", "prȋći", "prȋć", "prȋđem", "prȋđemo", "prȋđu", "príđi",
        "príđite", "príđoh", "prìšao", "prìšli", "prìšavši", "prìlaziti", "prìlazila", "prìlazili", "bȋvši",
        "bȋvšemu", "bȋvšima", "vlȃs", "vlȃsi", "vlásima", "klȏmpa", "klȏmpu", "klȏmpama", "ožívjeti", "ožívio",
        "ožívjećete", "ožíveti", "ožíveste", "ožívećete", "ožíviti", "ožívilo", "ožívile", "òživljen", "òživljenoga",
        "òživljenima", "zažívjeti", "zažívio", "zažívjećete", "zažíveti", "zažíveste", "zažívećete", "prežívjeti",
        "prežívjele", "prežíveo", "žívjeti", "žíveti", "žíve", "žívljenje", "žívljenju", "žívljenjem", "nažívjeti",
        "nažívio", "nažívjećete", "nažíveti", "nažíveste", "nažívećete", "užívjeti", "užívio", "užívjećete",
        "užíveti", "užíveste", "užívećete", "sažívjeti", "sažívio", "sažívjećete", "sažíveti", "sažíveste",
        "sažívećete", "žȉvost", "žȉvahan", "žȉvahna", "žȉvahnom", "žȉvahnima", "vrábac", "vrápca", "vrápci",
        "vrápcima", "vrȃpče", "vrȃbaca", "vràpčić", "vràpčićem", "vràpčićima", "svrábac", "svrápca", "svrápci",
        "svrápcima", "svrȃbaca", "svrȃb", "svrȃbu", "svrȃbom", "slánac", "slánca", "slánci", "sláncima", "slȃnaca",
        "incidènt", "incidèntom", "incidèntima", "incidènata", "incidèntna", "incidèntnom", "incidèntnima",
        "incidèntan", "rȁsuo", "rȁsuli", "rȁsuvši", "rȁsut", "rȁsutoga", "rȁsutima", "rasúlo", "rasúlom", "rasúće",
        "rasúću", "rasúćem", "tȍplomjer", "tȍplomjerom", "tȍplomjerima", "tȍplomer", "tȍplomerom", "tȍplomerima",
        "rȏd", "rȍda", "rȍdom", "ròdu", "rȍdovi", "rȍdove", "rȍdovima", "rȍdbina", "rȍdbinu", "rȍdbinama", "rȍdna",
        "rȍdnom", "rȍdnima", "kȏda", "kȏdom", "kȏdna", "kȏdnom", "kȏdnima", "kodírati", "kodírala", "kodírali",
        "hipotéza", "hipotézu", "hipotézama", "hipòtetska", "hipòtetskom", "hipòtetskima", "hipotètičan",
        "hipotètična", "hipotètičnom", "hipotètičnima", "tíme", "njíme", "tȋm", "tȋmu", "tȋmom", "tímovi", "tímove",
        "tímovima", "tȋmska", "tȋmskom", "tȋmskima", "zíma", "zímom", "zímama", "zȋmu", "zȋmi", "zȋmska", "zȋmskom",
        "zȋmskima", "zimòvati", "zimòvala", "zimòvali", "gràđevina", "gràđevinu", "gràđevinama", "grȁđevinska",
        "grȁđevinskom", "grȁđevinskima", "grȁđevna", "grȁđevnom", "grȁđevnima", "građevìnar", "građevinára",
        "građevináre", "građevinárima", "građevinárstvo", "građevinárstvu", "građevinárstvom", "stàtut", "statútom",
        "statútima", "stȁtutarna", "stȁtutarnom", "stȁtutarnima", "stȁtutaran", "zóna", "zónu", "zónama", "zȏnska",
        "zȏnskom", "zȏnskima", "kontròlisati", "kontròlisalo", "kontròlisavši", "kontròlišem", "kontròlišete",
        "kontròlišite", "kontròlisan", "kontròlisanoga", "kontròlisanima", "kontròlisanje", "kontròlisanju",
        "kontròlisanjem", "kontrolírati", "kontrolíralo", "kontrolírale", "inteligéncija", "inteligénciju",
        "inteligéncijama", "mȋsao", "mȋšlju", "míslima", "mȉslim", "mȉslimo", "mȉsle", "mȉsli", "mȉslila", "mȉslile",
        "mȉšljenje", "mȉšljenju", "mȉšljenjem", "mìsaon", "mìsaonoga", "mìsaonima", "ljȗdi", "ljȗde", "ljúdima",
        "ljùdska", "ljùdskom", "ljùdskima", "provláčiti", "provláčilo", "provláčite", "pròvlačim", "pròvlači",
        "pròvlače", "pròvlačen", "pròvlačenoga", "pròvlačenima", "provláčenje", "provláčenju", "provláčenjem",
        "eksperimènt", "eksperimèntom", "eksperimèntima", "eksperimènata", "ȅksperimentalna", "ȅksperimentalnom",
        "ȅksperimentalnima", "ȅksperimentalan", "eksperimentírati", "eksperimentírala", "eksperimentírali", "epizóda",
        "epizódu", "epizódama", "ȅpizodna", "ȅpizodnom", "ȅpizodnima", "ȅpizodan", "neandertálac", "neandertálca",
        "neandertálci", "neandertálcima", "neandèrtalaca", "neandèrtalska", "neandèrtalskom", "neandèrtalskima",
        "sèlektor", "sèlektorom", "sèlektorima", "sèlektorska", "sèlektorskom", "sèlektorskima", "jugoslávija",
        "jugosláviju", "jugoslávijom", "jugoslàven", "jugoslavéna", "jugoslavéne", "jugoslavénima", "jugoslàvenska",
        "jugoslàvenskom", "jugoslàvenskima", "kćȋ", "kćȇr", "kćȅri", "kćȅrju", "kćèrima", "kćérka", "kćérku",
        "kćérkama", "kćérci", "kóka", "kóku", "kókama", "šȕma", "šȕmu", "šȕmama", "šȕmska", "šȕmskom", "šȕmskima",
        "šȕmar", "šȕmarom", "šȕmarima", "šȕmarska", "šȕmarskom", "šȕmarskima", "šumòvit", "šumòvitoga", "šumòvitima",
        "šumàrija", "šumàriju", "šumàrijama", "šȗm", "šúmovi", "šúmove", "šúmovima", "prèpuniti", "prèpunilo",
        "prèpunile", "prèpunim", "prèpuniš", "zvȗčnik", "zvȗčniku", "zvȗčnike", "zvȗčnici", "zvȗčnicima", "zvȗčno",
        "zvȗčnom", "zvȗčnima", "zvúčna", "vòda", "vòdom", "vòdama", "vȍdu", "vòdena", "vòdenom", "vòdenima", "vòditi",
        "vòdilo", "vòdite", "vȍdim", "vȍdimo", "vȍđen", "vȍđenoga", "vȍđenima", "vȍđa", "vȍđu", "vȍđama", "pódzeman",
        "pódzemna", "pódzemnom", "pódzemnima", "pódzemlje", "pódzemlju", "pódzemljima", "pȗž", "púža", "púžem",
        "púževi", "púževe", "púževima", "mȗž", "mȗžu", "mȗžem", "mȕževi", "mȕževe", "mȕževima", "nòga", "nògom",
        "nògama", "nȍgu", "nòzi", "osramòtiti", "osramòtilo", "osramòtite", "osràmotim", "osràmote", "osràmoćen",
        "osràmoćenoga", "osràmoćenima", "zasrámiti", "zasrámilo", "zasrámile", "zàsramim", "zàsrame", "zàsramljen",
        "zàsramljenoga", "zàsramljenima", "finalizírati", "finalizírala", "strukturírati", "strukturírala",
        "distribuírati", "distribuírala", "žirírati", "žirírala",
    ];
    // Ekavian spellings
    #[rustfmt::skip]
    const EKAVIAN: &[&str] = &[
        "ćérka", "ćérku", "ćérkama", "ćérci", "ćȇr", "ćȅri", "ćȅrju", "ćèrima", "prèpun", "prèpunoga", "prèpunima",
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &marked in WORDS.iter().chain(EKAVIAN) {
            let plain: String = marked.chars().map(unmarked).filter(|&c| c != '\u{300}').collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                assert_eq!(stress_of(&read(&frontend, &text), 0), wanted, "{language:?}: {text}");
            }
        }
    }
}

/// The accent queue and the test results of 26 December 2026 (ISSUES.md I-200,
/// I-3, I-43, I-58, I-76, I-87 to I-90, I-130, I-171): each word in its forms, as
/// the maintainer marked it, the tone and the other cases as HJP and Školski
/// rječnik have them; and the words formed from them.
#[test]
fn the_accent_queue_and_the_test_results_of_2026_12_26() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        // the queue
        "bȍlestan", "bȍlesna", "bȍlesnih", "bȍlesnoga", "bolèsnik", "bolesníka", "bolesníci", "bolesníkom", "bolèsnica",
        "bolèsničkim", "brȏd", "brȍda", "brȍdu", "brȍdom", "brȍdovi", "brȍdovima", "dnȇvno", "dnȇvni", "dnȇvnih",
        "dnȇvnik", "dòbiva", "dòbivam", "dòbivamo", "dobívati", "dobívaju", "dóza", "dóze", "dózama", "krùmpir",
        "krumpíra", "krumpíri", "krumpírom", "kúna", "kúne", "kúnama", "kúpac", "kúpca", "kúpci", "kúpcima", "kȗpaca",
        "kúpnja", "kúpnju", "lȗd", "lúda", "lȗdi", "lȗdo", "lȗdim", "mȏre", "mȏra", "mȏru", "mȏrem", "pȋn", "pȋna",
        "pȋnom", "prólaz", "prólaza", "prólazu", "prólaznik",
        "prólaznici", "prólazna", "prólaznost", "pròpisano", "pròpisan", "pròpisane", "rázred", "rázreda", "rázredima",
        "rázredni", "sájam", "sájma", "sájmovi", "sájamski", "stùpac", "stúpcem", "stúpca", "stúpci", "stúpcima",
        "stȗpaca", "ȗra", "ȗre", "ȗru", "ȗrama", "vȃn", "zájam", "zájma", "zájmovi", "zvȗčnicima", "zvȗčnik",
        "zvȗčnika", "cigarète", "cigarèta", "cigarètama", "desétak", "izáđi", "izáđite", "ìzađem", "mogúćnosti",
        "mogúćnost", "mogúćnošću", "naglàšava", "naglàšavam", "naglašávati", "naglašávaju", "popìjena", "popìjeno",
        "poduzéće", "poduzéća", "poduzéćima", "situácija", "situácije", "situácijama", "stotínjak", "člànak",
        "článku", "článka", "článci", "člȃnaka", "šétali", "šétati", "šétao", "šȇtam", "šȇtamo", "šȇta", "šétaju",
        "šétnja", "šétnjom", "šȇće", "šȇćem", "šȇćemo",
        // the test results
        "gràđevina", "gràđevinu", "stàtut", "statúta", "bùdžet", "bùdžeta", "investítor", "investítora", "prevarànt",
        "prevarànta", "própust", "própusta", "tȋm", "tímovi", "tímovima", "žirí", "žirìja", "mljekárnica",
        "mlekárnica", "plàfon", "plafóna", "plafónom", "jùnak", "junáka", "junáci", "pròtivim", "zagòvaram",
        "rekvìzit", "rekvizíta", "koríštenje", "koríštenjem", "ostávljanja", "ostávljanje", "pòkriveni", "pòkriven",
        "ùmetanje", "ùmetanja", "instrùment", "instrùmenta", "paùzira", "pauzírati", "prédsednik", "prédsjednik",
        "prédsjednica", "prédsedništvo", "èvropski", "èuropski", "èvropskoga", "pròveri", "pròvjeri", "pròveriti",
        "òsvježeno", "òsveženo", "izgòvaraj", "izgòvaram", "izgovárati", "kontròlira", "kontrolírati", "dàljinski",
        "dàljinskim", "ùpita", "upítati",
    ];
    // Stressed on the first syllable, with the second long after it
    const LONG_AFTER: &[(&str, usize)] = &[("junak", 1), ("nivo", 1)];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            for text in [plain.clone(), plain.to_uppercase()] {
                let stress = stress_of(&read(&frontend, &text), 0);
                let same = matches!((&stress[..], &wanted[..]), ([(a, tone, x)], [(b, wish, y)])
                    if a == b && x == y && (tone == wish || *tone == Accent::Neutral));
                assert!(same, "{language:?} {text}: {stress:?}, not {wanted:?}");
            }
        }
        for &(text, long) in LONG_AFTER {
            let vowels = nuclei(&read(&frontend, text));
            assert!(vowels[0].stressed && !vowels[0].is_long && vowels[long].is_long, "{language:?} {text}");
        }
    }
}

/// The words the maintainer corrected in the results of 27 December 2026
/// (ISSUES.md I-200), with their paradigms and what is formed from them, and
/// proizvodi and proizvode, the noun's or the verb's by the clause.
#[test]
fn the_test_results_of_2026_12_27() {
    // The sentence, the word asked about, and how it is read
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("Proizvod je nov", 0, "pròizvod"), ("proizvodu", 0, "pròizvodu"), ("proizvodom", 0, "pròizvodom"),
        ("Popis svih proizvoda", 2, "pròizvoda"), ("PROIZVODIMA", 0, "pròizvodima"),
        ("Proizvodi", 0, "pròizvodi"), ("Naši proizvodi su skupi", 1, "pròizvodi"),
        ("Mliječni proizvodi", 1, "pròizvodi"), ("Proizvodi za kosu", 0, "pròizvodi"),
        ("Dodajte proizvode u košaricu", 1, "pròizvode"), ("Kupujem ekološke proizvode", 2, "pròizvode"),
        ("Tvrtka proizvodi hranu", 1, "proìzvodi"), ("Proizvodi se u Kini", 0, "proìzvodi"),
        ("Auto koji se proizvodi u Kini", 3, "proìzvodi"), ("Krave proizvode mlijeko", 1, "proìzvode"),
        ("Oni ne proizvode ništa", 2, "proìzvode"), ("Pčele koje proizvode med", 2, "proìzvode"),
        ("proizvođač", 0, "proizvòđač"), ("proizvodnja", 0, "proizvòdnja"), ("proizvoditi", 0, "proizvòditi"),
        ("proizvodeći", 0, "proìzvodeći"), ("proizvodni", 0, "prȍizvodni"),
        ("Zagovornik mira", 0, "zàgovornik"), ("zagovornika", 0, "zàgovornika"), ("zagovornici", 0, "zàgovornici"),
        ("zagovornica", 0, "zàgovornica"), ("zagovornički", 0, "zàgovornički"), ("Zagovaram mir", 0, "zagòvaram"),
        ("Prihvaćam uvjete", 1, "úvjete"), ("uvjet", 0, "úvjet"), ("UVJETIMA", 0, "úvjetima"),
        ("uvjetno", 0, "úvjetno"), ("uvjetan", 0, "úvjetan"), ("uvjetovano", 0, "úvjetovano"),
        ("uvjetuje", 0, "úvjetuje"), ("preduvjeti", 0, "predúvjeti"), ("bezuvjetno", 0, "bȅzuvjetno"),
        ("Izvučem karticu iz utora", 1, "kàrticu"), ("Izvuci karticu iz utora", 1, "kàrticu"),
        ("Ne zaboravi ključeve", 2, "kljúčeve"), ("Ključ je u bravi", 0, "kljȗč"), ("ključa", 0, "kljúča"),
        ("ključem", 0, "kljúčem"), ("Deset ključeva", 1, "kljúčeva"), ("ključni", 0, "kljȕčni"),
        ("ključna", 0, "kljȕčna"), ("ključić", 0, "kljùčić"),
        ("Stol za jednog do četiri gosta", 0, "stȏl"), ("stola", 0, "stòla"), ("Na stolu je knjiga", 1, "stòlu"),
        ("stolovi", 0, "stòlovi"), ("stolno", 0, "stȏlno"), ("stolnjak", 0, "stȏlnjak"), ("stolca", 0, "stólca"),
        ("Popij jednu do dvije tablete", 4, "tablète"), ("tableta", 0, "tablèta"), ("tabletama", 0, "tablètama"),
        ("Popio je pet tableta", 3, "tabléta"), ("Popušio je pet cigareta", 3, "cigaréta"),
        ("Tablet je na stolu", 0, "tàblet"),
        // The next results, of the same day
        ("Dodajte proizvode u košaricu", 3, "kòšaricu"), ("Košarica je prazna", 0, "kòšarica"),
        ("KOŠARICE", 0, "kòšarice"), ("košarici", 0, "kòšarici"), ("košaricom", 0, "kòšaricom"),
        ("košaricama", 0, "kòšaricama"), ("Košara je puna", 0, "kòšara"), ("košare", 0, "kòšare"),
        ("košaru", 0, "kòšaru"), ("košarama", 0, "kòšarama"), ("Kupi pet košara", 2, "kȍšara"),
        ("košarka", 0, "kòšarka"), ("košarku", 0, "kòšarku"), ("košarci", 0, "kòšarci"),
        ("košarkaš", 0, "košàrkaš"), ("košarkaša", 0, "košarkáša"), ("košarkaši", 0, "košarkáši"),
        ("košarkaški", 0, "košàrkaški"), ("Košarkaška momčad", 0, "košàrkaška"),
        ("košarkašica", 0, "košarkàšica"), ("košarački", 0, "košàrački"), ("košaraštvo", 0, "košaráštvo"),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            let (stress, wanted) = (stress_of(&read(&frontend, text), word), stress_of(&read(&frontend, marked), 0));
            assert_eq!(wanted.len(), 1, "{marked}");
            let same = matches!((&stress[..], &wanted[..]), ([(a, tone, x)], [(b, wish, y)])
                if a == b && x == y && (tone == wish || *tone == Accent::Neutral));
            assert!(same, "{language:?} {text}: {stress:?}, not {marked}");
        }
    }
}

/// Words nobody had listed, which the voices stressed on another syllable until
/// tables/stress.txt and the endings of `measured_ending()` (ISSUES.md I-201)
#[test]
fn common_words_have_the_accents_of_the_speakers_and_the_dictionaries() {
    #[rustfmt::skip]
    const TABLE: &[&str] = &[
        "repùblika", "repùblike", "zakonodàvstvo", "zakonodàvstva", "parlamènt", "parlamènta",
        "korèktno", "ȁpsolutno", "demòkratski", "kùlturan", "kùlturna", "stȁbilan", "mȍderan", "àktivan",
        "bánka", "bánke", "brȏj", "brȍja", "klȗb", "kríza", "prómet", "hlȃdnjak", "kapacìtet", "kapacitéta",
        "nòvine", "vìsoko", "vìsoka", "bogàtiji", "vjerojátnost",
        "trȗdim", "trúditi", "rezùltira", "rezultíraju", "sàčekati", "bòriti", "òtvaram", "otváraju",
    ];
    #[rustfmt::skip]
    const ENDINGS: &[&str] = &[
        "mitològičar", "mitològičarka", "retòričaru", "skȁndalozna", "glȁmurozan", "karizmàtičan",
        "sugestibilìtet", "sugestibilitéta", "ràznošenje", "spròvođenja", "neizvèdivo", "neprilagòdljivost",
        "plahòvit", "stjenòvita", "školskográdnja", "djevičànstvo", "vinogradárstvo", "regulárnost",
        "senzuálnosti", "masívnost", "revalorìzator", "prosvjètitelja", "ciklòstilac",
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &marked in TABLE.iter().chain(ENDINGS) {
            let plain: String = marked.chars().map(unmarked).collect();
            let (stress, wanted) = (stress_of(&read(&frontend, &plain), 0), stress_of(&read(&frontend, marked), 0));
            let same = matches!((&stress[..], &wanted[..]), ([(a, tone, x)], [(b, wish, y)])
                if a == b && x == y && (tone == wish || *tone == Accent::Neutral));
            assert!(same, "{language:?} {plain}: {stress:?}, not {marked}");
        }
    }
}

/// Common verbs with the accents of Školski rječnik and HJP in every form
/// (ISSUES.md I-199): the present and both participles, and the nouns that are
/// spelled like one of them.
#[test]
fn common_verbs_have_the_accents_of_the_dictionaries() {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "òstajati", "òstajem", "òstaje", "òstajao", "pòčinje", "pòčinjao", "djȅlovati", "djȅluje", "djȅlovanje",
        "pòstajati", "pòstaje", "pomágati", "pòmažem", "òvisi", "òvisio", "prìpada", "ùzimati", "ùzima",
        "ùzimaju", "òbavljam", "òbavljanje", "pòdsjeća", "ùbija", "ubíjati", "izdvájati", "ìzdvaja", "prìhvaća",
        "osigùrati", "ùpravlja", "ùpravljanje", "dòčekati", "dòčeka", "pretpòstavlja", "supròtstavlja",
        "zanemáriti", "zanèmaren", "ogràničiti", "ogràničen", "izvúčem", "izvúci", "izvùčen", "ìzvukao",
        "privúčem", "zatèčem", "zàtekao", "izrèčem", "izrèčen", "ispèčem", "ukrádem", "povèdem", "privèdem",
        "dovèzem", "pòmogao", "ìzašao", "pòstigao", "pòdigao", "nàišao", "pòbjegao", "pòbegao", "pòstignut",
        "pòdignut", "prȅuzet", "prȅuzeta", "ȍduzet", "pȍduzete", "ȕpoznat", "ȕpoznata", "prȅpoznat", "odbìjen",
        "dòživim", "prèživim", "ìzvolim", "ùvidjeti", "òblikuj", "ȉmenuj", "nástoj", "odùstaj", "gòvoren",
        "dònošen", "nàvođen", "ìznošen", "prènošen", "kȕpovan", "dȁrovan", "orgànizovan", "àngažovan",
        "regùlisati", "regùlišem", "infòrmisan", "formùlisan", "defìnišem", "zaùstavi", "zabòravi", "izàberem",
        "òpere", "ùgovori", "ùgovore", "òdaziva", "ìzazovan",
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &marked in WORDS {
            let plain: String = marked.chars().map(unmarked).collect();
            let wanted = stress_of(&read(&frontend, marked), 0);
            let stress = stress_of(&read(&frontend, &plain), 0);
            let same = matches!((&stress[..], &wanted[..]), ([(a, tone, x)], [(b, wish, y)])
                if a == b && x == y && (tone == wish || *tone == Accent::Neutral));
            assert!(same, "{language:?} {plain}: {stress:?}, not {wanted:?}");
        }
        // The noun at the head of a clause, and the command
        for (text, syllable) in [
            ("Dogovori su potpisani", 0),
            ("Dogovori sastanak", 2),
            ("Ugovori vrijede", 0),
            ("Doživi nešto novo", 1),
            ("Doživite nešto novo", 1),
            ("Preživi rat", 1),
        ] {
            assert_eq!(stress_of(&read(&frontend, text), 0)[0].0, syllable, "{language:?} {text}");
        }
    }
}

/// The queue and the test results of 26 December 2026 inside a clause: the
/// sentences of the maintainer, and those that hold the other word.
#[test]
fn readings_by_context_of_the_accent_queue_of_2026_12_26() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, usize, bool)] = &[
        // to gather and to buy: the word, its stressed syllable, whether long
        ("Kupi prnje", 0, 0, false), ("Kupi se i odlazi", 0, 0, false), ("Kupi to što si prosuo", 0, 0, false),
        ("Kupi svoje krpe i izađi van", 0, 0, false), ("Kupi svoje krpe i izađi van", 4, 1, true),
        ("Kupi", 0, 0, true), ("kupi mi auto", 0, 0, true), ("Kupi cigarete", 0, 0, true),
        ("Danas kupi mlijeko", 1, 0, true), ("Ne zaboravi kupiti kruh", 2, 0, true), ("Kupi mi krpe", 0, 0, true),
        // to swear, and the money
        ("Kune se u svoju djecu", 0, 0, false), ("Ne kuni se", 1, 0, false), ("Dvije kune", 1, 0, true),
        // the passages and the omissions, and the verbs
        ("Hodali smo kroz prolaze", 3, 0, true), ("Dani prolaze", 1, 0, false), ("Veliki propusti", 1, 0, true),
        // the verbs of the test results
        ("On nastupa u Zagrebu", 1, 0, false), ("Pojave se greške", 0, 0, false), ("Pojave su rijetke", 0, 0, false),
        ("Marko upita gdje je knjiga", 1, 0, false), ("Ona proveri poštu", 1, 0, false),
        // the future of biti, and the being
        ("Muzej biće otvoren", 1, 0, false), ("Živo biće", 1, 0, true),
        // delo: a work or a deed, and a part
        ("Osumnjičen je za krivična dela", 4, 0, false), ("Broj krivičnih dela raste", 2, 0, false),
        ("Njegova dela su poznata", 1, 0, false), ("Uhvaćen je na delu", 3, 0, false),
        ("Iz tog dela grada", 2, 0, true), ("U ovom delu grada", 2, 0, true), ("Na delu puta je zastoj", 1, 0, true),
        // names of other languages
        ("Čajkovskij je skladatelj", 0, 1, false), ("Dostojevski je pisac", 0, 2, false), ("Lech Valensa", 1, 1, false),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, syllable, long) in cases {
            let stress = stress_of(&read(&frontend, text), word);
            assert!(
                matches!(stress[..], [(at, _, is_long)] if at == syllable && is_long == long),
                "{language:?} {text}: {stress:?}"
            );
        }
    }
}

/// The accent queue of 25 December 2026 (ISSUES.md I-171) inside a clause: the
/// sentences of the queue, and those that hold the other word.
#[test]
fn readings_by_context_of_the_accent_queue_of_2026_12_25() {
    // The sentence, the word asked about, and how it is read
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("Danas sam sam.", 2, "sȃm"), ("Sve sam napravio sam.", 3, "sȃm"), ("Sam ću se time pozabaviti.", 0, "sȃm"),
        ("Sam ću otići kod mame.", 0, "sȃm"), ("Bio je sam kod kuće.", 2, "sȃm"), ("Živim sam.", 1, "sȃm"),
        ("Nisam sam.", 1, "sȃm"), ("Ostao sam sam.", 2, "sȃm"), ("Mislio sam da sam sam.", 4, "sȃm"),
        ("Sam sam to napravio.", 0, "sȃm"), ("I sam sam to vidio.", 1, "sȃm"), ("Popravio ga je sam.", 3, "sȃm"),
        ("Popravio ga sam jučer.", 2, "sȃm"), ("Ne mogu to napraviti sam.", 4, "sȃm"), ("Ja sam sam.", 2, "sȃm"),
        ("Na sam dan utakmice.", 1, "sȃm"), ("Mogu li sam otići?", 2, "sȃm"),
        ("Problem sam po sebi nije velik.", 1, "sȃm"), ("Bila sam sama.", 2, "sáma"),
        ("Upalilo se samo od sebe.", 2, "sámo"), ("ovo radim za vas.", 3, "vȃs"),
        ("definitivno glasam za vas.", 3, "vȃs"), ("mislim na vas.", 2, "vȃs"),
        ("Ovo se odnosi i na vas gospodine.", 5, "vȃs"), ("Molim vas prestanite!", 1, "vȁs"),
        ("Pitam vas još jednom.", 1, "vȁs"), ("Gledam vas sve.", 1, "vȁs"),
        ("Ako vas još jednom vidim ovdje,", 1, "vȁs"), ("da vas nema!", 1, "vȁs"), ("Radimo za sve vas.", 3, "vȃs"),
        ("Nadam se da ćeš napokon odrasti.", 5, "òdrasti"), ("Daj odrasti već jednom,", 1, "odrásti"),
        ("Odrasti već jednom!", 0, "odrásti"), ("Teško je odrasti u siromaštvu.", 2, "òdrasti"),
        ("Rasulo se lišće.", 0, "rȁsulo"), ("Rasula se kosa.", 0, "rȁsula"),
        ("Dogodilo se totalno rasulo.", 3, "rasúlo"), ("Dogodilo se rasulo.", 2, "rasúlo"),
        ("Lišće se rasulo po dvorištu.", 2, "rȁsulo"), ("Došlo je do rasula.", 3, "rasúla"),
        ("Država je u rasulu.", 3, "rasúlu"), ("Ostala sam živa.", 2, "žíva"), ("Živa sam.", 0, "žíva"),
        ("Iscurila je živa iz toplomjera.", 2, "žȉva"), ("Živa je tekući metal.", 0, "žȉva"),
        ("Hvala bogu da je živa.", 4, "žíva"), ("Pišem programski kod.", 2, "kȏd"), ("Kod je nestabilan.", 0, "kȏd"),
        ("Kod se ne može kompilirati.", 0, "kȏd"), ("Pišem novi kod.", 2, "kȏd"),
        ("Stari kod je bio nestabilan.", 1, "kȏd"), ("Kod prihvaćen.", 0, "kȏd"), ("Unesite kod.", 1, "kȏd"),
        ("Skeniraj QR kod ulaza.", 3, "kȏd"), ("Programski kod stranice.", 1, "kȏd"),
        ("Ne bavim se time.", 3, "tíme"), ("Time je rasprava završena.", 0, "tíme"),
        ("Što misliš pod tim.", 3, "tȋm"), ("Mi smo dobar tim.", 3, "tȋm"), ("Nemam ništa s njime.", 3, "njíme"),
        ("Pio sam i te stvari.", 3, "tȇ"), ("Ne zanima me ništa u vezi te žene.", 6, "tȇ"),
        ("Nemam komentara u vezi te situacije.", 4, "tȇ"), ("Ne poznajem te ljude.", 2, "tȇ"),
        ("Te godine bio je rat.", 0, "tȇ"), ("Te večeri padala je kiša.", 0, "tȇ"),
        ("Iz te kuće nitko nije izašao.", 1, "tȇ"), ("Sve te stvari su moje.", 1, "tȇ"),
        ("On misli na mene.", 1, "mȉsli"), ("On misli da sam ja stara.", 1, "mȉsli"),
        ("Ne čujem vlastite misli.", 3, "mȋsli"), ("Ubit će me ove misli.", 4, "mȋsli"),
        ("Moje misli su usmjerene na nju.", 1, "mȋsli"), ("Ostavi te naopake misli.", 3, "mȋsli"),
        ("Ostavi te naopake misli.", 1, "tȇ"), ("Puno mojih misli.", 2, "mísli"),
        ("Dijete misli da je pametno.", 1, "mȉsli"), ("Što ona misli o tome?", 2, "mȉsli"),
        ("Šuma je zelena.", 0, "šȕma"), ("Hodam kroz šumu.", 2, "šȕmu"), ("Medvjed živi nasred šume.", 3, "šȕme"),
        ("Vuk je u šumi.", 3, "šȕmi"), ("Hrvatska je zemlja prepuna lijepih šuma.", 5, "šȗma"),
        ("Ne čujem ništa od prejakog šuma u zvučnicima.", 5, "šȗma"), ("Otišao je u gustu šumu.", 4, "šȕmu"),
        ("Voda teče.", 0, "vòda"), ("Pijem vodu.", 1, "vȍdu"), ("Voda je zagađena.", 0, "vòda"),
        ("Bistra voda teče.", 1, "vòda"), ("Zemlja je prepuna podzemnih voda.", 4, "vóda"),
        ("Vode ga u zatvor.", 0, "vȍde"), ("Neka me vode pijanog.", 2, "vȍde"),
        ("Muž i žena vode ljubav.", 3, "vȍde"), ("Čaša vode.", 1, "vòde"), ("Nema vode ni struje.", 1, "vòde"),
        ("Oni vode računa o svemu.", 1, "vȍde"), ("Putevi koji vode do mora.", 2, "vȍde"),
        ("Vode se povlače.", 0, "vòde"), ("Slomio sam nogu.", 2, "nȍgu"), ("Imam jednu nogu.", 2, "nȍgu"),
        ("Želim vidjeti tvoju nogu.", 3, "nȍgu"), ("Želim pokazati moju nogu.", 3, "nȍgu"),
        ("Imam svoju nogu.", 2, "nȍgu"), ("Pas sjedi pored mojih nogu.", 4, "nógu"),
        ("Osjećam miris tvojih nogu.", 3, "nógu"), ("Od glave do nogu.", 3, "nógu"),
        ("Nasjeckaj glavicu luka.", 2, "lȕka"), ("Luka je pun brodova.", 0, "lúka"),
        ("Zračna luka Zagreb.", 1, "lúka"), ("Vidio sam Luku.", 2, "lúku"), ("Burek s lukom.", 2, "lȕkom"),
        ("Tete vode djecu u park.", 1, "vȍde"), ("Ako to učinite,", 2, "ùčinite"),
        ("Učinite to odmah.", 0, "učìnite"), ("Učini to!", 0, "učìni"), ("Da on to učini.", 3, "ùčini"),
        ("Napusti sobu!", 0, "napústi"), ("Ako napusti sobu,", 1, "nàpusti"), ("Kliknite Napusti.", 1, "napústi"),
        ("Zatvori prozor.", 0, "zatvòri"), ("Zatvori su puni.", 0, "zátvori"), ("Uštedi novac.", 0, "uštédi"),
        ("Fata kuha kavu.", 0, "fáta"), ("Fata morgana u pustinji.", 0, "fȁta"),
        ("Vidio sam Davida i Davidova brata.", 4, "dávidova"), ("Mujo i Fata idu u grad.", 0, "mújo"),
        ("Vidio sam Muju.", 2, "múju"), ("Na tragu smo rješenja.", 1, "trágu"),
        ("Virus provlači konac.", 1, "pròvlači"), ("Ti si sam kriv.", 2, "sȃm"),
        ("Čovjek mora sam odlučiti.", 2, "sȃm"), ("Daj mi vode.", 2, "vòde"), ("Bojim se vode.", 2, "vòde"),
        ("Natoči vode do vrha čaše.", 1, "vòde"), ("Nestašica vode izaziva sporove među državama.", 1, "vòde"),
        ("Kod nas vode nema već dva dana.", 2, "vòde"), ("Svi putovi vode u Rim.", 2, "vȍde"),
        ("Roditelji vode psa u šetnju.", 1, "vȍde"), ("Donesi mi te papire.", 2, "tȇ"),
        ("Ne diraj te žice.", 2, "tȇ"), ("Vidiš li te ljude?", 2, "tȇ"), ("Radim kod te žene.", 2, "tȇ"),
        ("Unesi kod i pritisni Enter.", 1, "kȏd"), ("Volim biti sam.", 2, "sȃm"), ("Jesi li sam doma?", 2, "sȃm"),
        ("Moram to sam napraviti.", 2, "sȃm"), ("Želim da budem sam.", 3, "sȃm"),
        ("Pas je ostao sam u stanu.", 3, "sȃm"), ("Ona previše misli.", 2, "mȉsli"),
        ("Koliko misli platiti?", 1, "mȉsli"), ("Moj misli isto.", 1, "mȉsli"), ("Ove misli prodati.", 1, "mȉsli"),
        ("Naše su misli s vama.", 2, "mȋsli"), ("Slomio je ruku i nogu.", 4, "nȍgu"),
        ("Podigni malo nogu.", 2, "nȍgu"), ("Masaža nogu.", 1, "nógu"), ("Oni žive od prodaje metala.", 1, "žíve"),
        ("Živa ograda bolja je od metalne ograde.", 0, "žíva"), ("Tlak je sto milimetara žive.", 4, "žȉve"),
        ("Kupujem šumu i zemljište.", 1, "šȕmu"), ("Trčim šumom svako jutro.", 1, "šȕmom"),
        ("Koliko voda košta?", 1, "vòda"), ("Stavi luka u salatu.", 1, "lȕka"), ("lukom i ajvarom.", 0, "lȕkom"),
        ("Kupili smo hranu u luci Ploče.", 4, "lúci"), ("Zagreb je povezan s lukom Ploče.", 4, "lúkom"),
        ("Smrdi po luku.", 2, "lȕku"), ("Tim Cook je direktor.", 0, "tȉm"), ("Vaš Tim.", 1, "tȋm"),
        ("Napustimo ovu zgradu!", 0, "napústimo"), ("Možemo li da napustimo zgradu?", 3, "nàpustimo"),
        ("Seljaci koke kolju u jesen.", 1, "kóke"),
    ];
    // sam, te and kod that lean on their neighbour, without an accent
    #[rustfmt::skip]
    let leaning: &[(&str, u16)] = &[
        ("Danas sam sam.", 1), ("Sve sam napravio sam.", 1), ("Danas sam luda.", 1), ("Ja sam taj.", 1),
        ("Danas sam bio u trgovini.", 1), ("Kada sam došao,", 1), ("iznenadio sam se.", 1),
        ("Šta mogu kad sam tvoj.", 3), ("Ostao sam sam.", 1), ("Mislio sam da sam sam.", 1),
        ("Mislio sam da sam sam.", 3), ("Sam sam to napravio.", 1), ("Kupio sam si auto.", 1),
        ("Vidio sam je jučer.", 1), ("Rekao sam sebi da stanem.", 1), ("Vratio sam se i zaplakao sam.", 5),
        ("Kad sam došao pobjegao sam.", 4), ("Umoran sam.", 1), ("Ovo je dio koji sam napisao.", 4),
        ("Zadovoljan sam.", 1), ("Zašto sam ovdje?", 1), ("Bio sam kod rođaka.", 2), ("Idem kod nje.", 1),
        ("Ostat ću kod kuće.", 2), ("Kod kuće je lijepo.", 0), ("Kod nekih ljudi to ne radi.", 0),
        ("Spavao je kod Ivana.", 2), ("Ušao je te zaustavio prolaznika.", 2), ("Molim te dođi.", 1), ("Volim te.", 1),
        ("Vidim te svaki dan.", 1), ("Čuo sam te.", 2), ("Kupio je jabuke te kruške.", 3),
        ("Zatvorio je vrata te otišao.", 3), ("Dobar sam prijatelj.", 1), ("Gdje te boli?", 1), ("Svi te cijene.", 1),
        ("Bole li te noge?", 2), ("Volim te ljubavi.", 1), ("Zvali su te kolege s posla.", 2),
        ("Ako te bole noge,", 1), ("Kupio je kruh te jabuke.", 3), ("Obriši povijest te lozinke.", 2),
        ("Lijevo oko te boli?", 2), ("Radim kod te žene.", 1), ("Ljetujemo kod mora.", 1),
        ("Kod pada temperature javlja se magla.", 0), ("Idemo u bar kod plaže.", 3),
        ("Kod audio zapisa možete promijeniti brzinu.", 0), ("Danas sam sebi kupila cipele.", 1),
        ("Zadovoljan sam sobom.", 1), ("Neka sam mu rekla!", 1), ("Kraj mora sam proveo djetinjstvo.", 2),
        ("Ne mogu doći bolestan sam.", 4), ("Gladan sam mogu li nešto pojesti?", 1),
        ("Kad sam s tobom sretan sam.", 5), ("I sam sam to vidio.", 2),
    ];
    let clause = |frontend: &Frontend, text: &str| {
        let (body, end) = text.split_at(text.len() - 1);
        let punctuation = match end {
            "!" => Punctuation::Exclamation,
            "?" => Punctuation::Question,
            "," => Punctuation::Comma,
            _ => Punctuation::Period,
        };
        frontend.process(&chars(body), punctuation, false)
    };
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            assert_eq!(stress_of(&clause(&frontend, text), word), wanted, "{language:?} {text}");
        }
        for &(text, word) in leaning {
            assert_eq!(stress_of(&clause(&frontend, text), word), [], "{language:?} {text}");
        }
        // An accent written in the text wins
        for (text, word) in [("Pišem programski kȍd", 2), ("On ȉma tȅ stvari", 2), ("Moje mìsli", 1)] {
            assert!(!stress_of(&read(&frontend, text), word)[0].2, "{language:?} {text}");
        }
    }
}

/// The maintainer's rules of 25 December 2026 (ISSUES.md I-172): luka is long
/// but for the onion, šuma short but for the noise, the verb and the genitive
/// plural, and kod long after bar, QR, PIN and PUK. Half of the sentences were
/// written before the rules, the others against them.
#[test]
fn luka_suma_and_kod_are_told_apart() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("Slušalice s poništavanjem šuma.", 3, "šȗma"), ("Dijete sa šumom na srcu mora na kontrolu.", 2, "šȗmom"),
        ("Problem sa šumom riješen je novim kabelom.", 2, "šȗmom"),
        ("Ministarstvo planira obnovu šuma u Lici.", 3, "šȗma"),
        ("U avionu su nam dali sendvič bez luka.", 7, "lȕka"), ("Na trajektu sam jeo burek pun luka.", 6, "lȕka"),
        ("Luki je rođendan u subotu.", 0, "lúki"), ("Kod mi ne radi.", 0, "kȏd"),
        ("Topole šume uz rijeku.", 1, "šúme"), ("Vjerujem šumi više nego gradu.", 1, "šȕmi"),
        ("Taj kod više ne vrijedi.", 1, "kȏd"), ("Lovac je zategnuo luk i odapeo strijelu.", 3, "lȗk"),
        ("Luka je došao kući.", 0, "lúka"), ("Vidio sam Luku i Anu na trgu.", 2, "lúku"),
        ("Jučer sam s Lukom bio u kinu.", 3, "lúkom"), ("Dala sam knjigu Luki.", 3, "lúki"),
        ("Gdje je Luka?", 2, "lúka"), ("Pitaj Luku kad dolazi.", 1, "lúku"),
        ("Moj brat Luka uči svirati gitaru.", 2, "lúka"), ("Luka jede juhu.", 0, "lúka"),
        ("Luka kuha ručak.", 0, "lúka"), ("Marko i Luka peku meso.", 2, "lúka"), ("Tri luka", 1, "lúka"),
        ("Šetali smo lukom.", 2, "lúkom"), ("Luka je zatvorena zbog vjetra.", 0, "lúka"),
        ("Zračna luka je prepuna putnika.", 1, "lúka"), ("Brod ulazi u luku.", 3, "lȗku"),
        ("Hrvatska ima šest većih luka.", 4, "lúka"), ("Koliko luka ima ova obala?", 1, "lúka"),
        ("Mnogo luka nema dizalice.", 1, "lúka"), ("Popis luka i marina.", 1, "lúka"),
        ("Radnici luka stupili su u štrajk.", 1, "lúka"), ("Ravnatelj luka najavio je nova ulaganja.", 1, "lúka"),
        ("Od svih luka ova je najljepša.", 2, "lúka"), ("Jedrili smo od luke do luke.", 3, "lúke"),
        ("Jedrili smo od luke do luke.", 5, "lúke"), ("Prošetali smo starom lukom.", 3, "lúkom"),
        ("Upravlja lukom već deset godina.", 1, "lúkom"), ("Dimi se nad lukom.", 3, "lúkom"),
        ("Pogled na luku iz hotela je prekrasan.", 2, "lȗku"), ("Hotel se nalazi uz luku.", 4, "lȗku"),
        ("Sletjeli smo u zračnu luku Split.", 4, "lȗku"), ("Restoran u luci nudi svježu ribu.", 2, "lúci"),
        ("Jeli smo ribu u luci.", 4, "lúci"), ("Ukrcaj mesa u luku trajao je satima.", 3, "lȗku"),
        ("Riječka luka je najveća.", 1, "lúka"), ("Grad je poznat po luci.", 4, "lúci"),
        ("Kontejneri stoje pred lukom.", 3, "lúkom"), ("Obala bez luka i marina.", 2, "lúka"),
        ("Otok nema luku.", 2, "lȗku"), ("U luku su uplovila dva broda.", 1, "lȗku"),
        ("Između luka plovi trajekt.", 1, "lúka"), ("Gradovi s lukom brže rastu.", 2, "lúkom"),
        ("Mjesto s lukom i plažom.", 2, "lúkom"), ("Sigurna luka u oluji.", 1, "lúka"),
        ("Život je luka bez broda.", 2, "lúka"), ("Razvoj luka je prioritet vlade.", 1, "lúka"),
        ("Lučka uprava i luka Ploče.", 3, "lúka"), ("Vlasnik luka kupio je još jedan brod.", 1, "lúka"),
        ("Tko je Luka Modrić?", 2, "lúka"), ("Navijamo za Luku Modrića.", 2, "lúku"),
        ("Pozdravi Luku i Maju.", 1, "lúku"), ("Ovo je za Luku.", 3, "lúku"), ("Bez Luke nema zabave.", 1, "lúke"),
        ("Vela Luka je na Korčuli.", 1, "lúka"), ("Nema crvenog luka.", 2, "lȕka"),
        ("Dodajte malo crvenog luka.", 3, "lȕka"), ("Meso na bijelom luku.", 3, "lȕku"),
        ("Kruh s bijelim lukom.", 3, "lȕkom"), ("Salata od rajčice i crvenog luka.", 5, "lȕka"),
        ("Kilogram luka košta dva eura.", 1, "lȕka"), ("Nasjeckajte jednu glavicu luka.", 3, "lȕka"),
        ("Narežite pola luka na kolutove.", 2, "lȕka"), ("Popržite dva luka na ulju.", 2, "lȕka"),
        ("Stavi luka u juhu.", 1, "lȕka"), ("Dodaj luka i češnjaka.", 1, "lȕka"),
        ("Dodajte sitno sjeckanog luka.", 3, "lȕka"), ("Ćevapi s lukom.", 2, "lȕkom"),
        ("S lukom ili bez?", 1, "lȕkom"), ("Pizza s tunom i lukom.", 4, "lȕkom"),
        ("Pečeni krumpir s lukom.", 3, "lȕkom"), ("Volim meso s lukom.", 3, "lȕkom"),
        ("Juha od luka je francuski specijalitet.", 2, "lȕka"), ("Ne podnosim miris luka.", 3, "lȕka"),
        ("Smrdiš po luku.", 2, "lȕku"), ("Tko je pojeo pola luka?", 4, "lȕka"), ("Kupi luka i mrkve.", 1, "lȕka"),
        ("Trebam još luka.", 2, "lȕka"), ("Nemamo luka.", 1, "lȕka"), ("Ima li luka u ovoj salati?", 2, "lȕka"),
        ("Cijena luka je porasla.", 1, "lȕka"), ("Vezica mladog luka.", 2, "lȕka"),
        ("Dvije žlice nasjeckanog luka.", 3, "lȕka"), ("Pospite mladim lukom.", 2, "lȕkom"),
        ("Pirjajte meso na luku.", 3, "lȕku"), ("Umak od luka i vrhnja.", 2, "lȕka"),
        ("Pržite na luku pet minuta.", 2, "lȕku"), ("U loncu zagrijte ulje i dodajte luka.", 6, "lȕka"),
        ("Ima okus po luku.", 3, "lȕku"), ("Zašto ne voliš jela s lukom?", 5, "lȕkom"),
        ("Grah sa slaninom i lukom.", 4, "lȕkom"), ("Mladom luku odrežite korijen.", 1, "lȕku"),
        ("Gulaš ima previše luka.", 3, "lȕka"), ("Alergičan sam na sastojke iz luka.", 5, "lȕka"),
        ("Čaj od luka pomaže kod prehlade.", 2, "lȕka"), ("Sirup od crvenog luka i meda.", 3, "lȕka"),
        ("Omlet s lukom i sirom.", 2, "lȕkom"), ("Ne stavljaj luka u salatu.", 2, "lȕka"),
        ("Prelijte ribu lukom i maslinovim uljem.", 2, "lȕkom"), ("Luk je na stolu.", 0, "lȕk"),
        ("Dodaj crnog luka u čorbu.", 2, "lȕka"), ("Pasulj sa crnim lukom.", 3, "lȕkom"),
        ("Kruška i jagnjetina na mladom luku.", 5, "lȕku"), ("Hleb s belim lukom.", 3, "lȕkom"),
        ("Pet čena belog luka.", 3, "lȕka"), ("Isecite glavicu crnog luka na kolutove.", 3, "lȕka"),
        ("Ćevapi u lepinji sa lukom.", 4, "lȕkom"), ("Sarma s bijelim lukom.", 3, "lȕkom"),
        ("Vazdušna luka Nikola Tesla.", 1, "lúka"), ("Brod je ušao u luku.", 4, "lȗku"),
        ("Beograd ima dve luke.", 3, "lúke"), ("Pristanište i luka na Dunavu.", 2, "lúka"),
        ("Luka Bar u Crnoj Gori.", 0, "lúka"), ("Šuma je zelena.", 0, "šȕma"),
        ("Gusta šuma okružuje selo.", 1, "šȕma"), ("Tu više šuma ne raste.", 2, "šȕma"),
        ("Ova šuma je stara sto godina.", 1, "šȕma"), ("Iza kuće je šuma.", 3, "šȕma"), ("Šuma šumi.", 0, "šȕma"),
        ("Gori šuma kod Splita.", 1, "šȕma"), ("Naša šuma.", 1, "šȕma"), ("U daljini se vidi šuma.", 4, "šȕma"),
        ("Nema bijelog šuma.", 2, "šȗma"), ("Nema više šuma u zvučnicima.", 2, "šȗma"), ("Nema šuma.", 1, "šȗma"),
        ("Čuje se malo šuma.", 3, "šȗma"), ("Previše šuma na snimci.", 1, "šȗma"),
        ("Snimka ima previše šuma.", 3, "šȗma"), ("U slušalicama ima puno šuma.", 4, "šȗma"),
        ("Mikrofon hvata dosta šuma.", 3, "šȗma"), ("Ova snimka je puna šuma.", 4, "šȗma"),
        ("Smanjenje šuma.", 1, "šȗma"), ("Uklanjanje šuma iz snimke.", 1, "šȗma"), ("Glas bez šuma.", 2, "šȗma"),
        ("Od šuma se ništa ne čuje.", 1, "šȗma"), ("Odnos signala i šuma.", 3, "šȗma"),
        ("Aplikacija za smanjenje šuma.", 3, "šȗma"), ("Imaš li manje šuma s novim mikrofonom?", 3, "šȗma"),
        ("Toliko šuma nisam čuo nikad.", 1, "šȗma"), ("Koliko šuma ima na liniji?", 1, "šȗma"),
        ("Zbog pozadinskog šuma nisam ga razumio.", 2, "šȗma"), ("Zemlja je prepuna lijepih šuma.", 4, "šȗma"),
        ("Hrvatska ima mnogo šuma.", 3, "šȗma"), ("Zaštita šuma od požara.", 1, "šȗma"),
        ("Iz naših šuma nestaju vukovi.", 2, "šȗma"), ("Bio sam u šumi.", 3, "šȕmi"),
        ("Šetamo po šumi svaki dan.", 2, "šȕmi"), ("U gustoj šumi živi medvjed.", 2, "šȕmi"),
        ("U mračnoj mi se šumi noga stvori.", 4, "šȕmi"), ("Kuća je na šumi.", 3, "šȕmi"),
        ("Pričali smo o šumi.", 3, "šȕmi"), ("Potrčao je prema šumi.", 3, "šȕmi"), ("Divim se ovoj šumi.", 3, "šȕmi"),
        ("Izgubili su se u šumi.", 4, "šȕmi"), ("U ovoj staroj hrastovoj šumi ima gljiva.", 4, "šȕmi"),
        ("Živim u kolibi u šumi.", 4, "šȕmi"), ("U šumi šumi vjetar.", 1, "šȕmi"),
        ("Bolje poljubac u šumi nego deset u ruku.", 3, "šȕmi"), ("Približili smo se šumi.", 3, "šȕmi"),
        ("Pas laje negdje u šumi.", 4, "šȕmi"), ("Voda šumi.", 1, "šúmi"), ("Šumi more.", 0, "šúmi"),
        ("Vjetar šumi u krošnjama.", 1, "šúmi"), ("Kako lijepo šumi more.", 2, "šúmi"),
        ("Slušaj kako šumi potok.", 2, "šúmi"), ("Lišće šumi na vjetru.", 1, "šúmi"), ("More tiho šumi.", 2, "šúmi"),
        ("Šumi mi u ušima.", 0, "šúmi"), ("Stalno mi šumi u ušima.", 2, "šúmi"),
        ("Nešto šumi u zvučniku.", 1, "šúmi"), ("Radio šumi.", 1, "šúmi"), ("Šuma šumi.", 1, "šúmi"),
        ("Mikrofon šumi.", 1, "šúmi"), ("Zvučnik šumi kad pojačam.", 1, "šúmi"),
        ("Rijeka šumi pored kuće.", 1, "šúmi"), ("Da li ti šumi u ušima?", 3, "šúmi"),
        ("U glavi mi šumi.", 3, "šúmi"), ("Potok koji šumi.", 2, "šúmi"), ("Uho mi šumi.", 2, "šúmi"),
        ("U daljini šumi potok.", 2, "šúmi"), ("Zašto mi laptop šumi?", 3, "šúmi"),
        ("U šumi šumi vjetar.", 2, "šúmi"), ("Potok šumi u šumi.", 1, "šúmi"), ("Potok šumi u šumi.", 3, "šȕmi"),
        ("Šume su zelene.", 0, "šȕme"), ("Hrvatske šume.", 1, "šȕme"), ("Iz šume je izašao srndač.", 1, "šȕme"),
        ("Volim naše šume.", 2, "šȕme"), ("Sijeku šume.", 1, "šȕme"), ("Male šume nestaju.", 1, "šȕme"),
        ("Rub šume.", 1, "šȕme"), ("Gore šume u Portugalu.", 1, "šȕme"), ("Valovi šume.", 1, "šúme"),
        ("Borovi šume na vjetru.", 1, "šúme"), ("Uši mi šume.", 2, "šúme"), ("Šume mi uši.", 0, "šúme"),
        ("Zvučnici šume.", 1, "šúme"), ("Slušalice mi šume.", 2, "šúme"), ("Potoci šume u dolini.", 1, "šúme"),
        ("Krošnje šume na vjetru.", 1, "šúme"), ("Idem u šumu.", 2, "šȕmu"), ("Pogled na šumu.", 2, "šȕmu"),
        ("Šetam kroz šumu.", 2, "šȕmu"), ("Vidim šumu.", 1, "šȕmu"), ("Ušao je u gustu šumu.", 4, "šȕmu"),
        ("Krenuli su u šumu po gljive.", 3, "šȕmu"), ("Vatra se širi na okolnu šumu.", 5, "šȕmu"),
        ("Glas se gubi u pozadinskom šumu.", 5, "šúmu"), ("Snimka je nečujna u tolikom šumu.", 5, "šúmu"),
        ("Pričao je liječniku o šumu u ušima.", 4, "šúmu"), ("Radi se o šumu na srcu.", 3, "šúmu"),
        ("Prepoznajem ga po šumu.", 3, "šúmu"), ("Riječ je o bijelom šumu.", 4, "šúmu"), ("Hodam šumom.", 1, "šȕmom"),
        ("Šetali smo šumom.", 2, "šȕmom"), ("Lutao je gustom šumom.", 3, "šȕmom"),
        ("Brdo je prekriveno šumom.", 3, "šȕmom"), ("Kuća okružena šumom.", 2, "šȕmom"),
        ("Snimka sa šumom.", 2, "šȗmom"), ("Spavam s bijelim šumom.", 3, "šȗmom"),
        ("Zvuk s pozadinskim šumom.", 3, "šȗmom"), ("Imam problema sa šumom u slušalicama.", 3, "šȗmom"),
        ("Mikrofon s jakim šumom.", 3, "šȗmom"), ("Bijeli šum pomaže bebama da zaspu.", 1, "šȗm"),
        ("Čujem šum mora.", 1, "šȗm"), ("Liječnik je čuo šum na srcu.", 3, "šȗm"),
        ("Čuju se čudni šumovi.", 3, "šúmovi"), ("Šumovi u srcu nisu uvijek opasni.", 0, "šúmovi"),
        ("Uklonite šumove sa snimke.", 1, "šúmove"), ("More je šumjelo cijelu noć.", 2, "šúmjelo"),
        ("Lišće je šumilo.", 2, "šúmilo"), ("Vjetar je šumio.", 2, "šúmio"), ("Rijeka je šumila.", 2, "šúmila"),
        ("Počelo je šumiti u slušalicama.", 2, "šúmiti"), ("More će šumjeti.", 2, "šúmjeti"),
        ("Potok teče šumeći.", 2, "šúmeći"), ("Ja šumim kao more.", 1, "šúmim"), ("Bar kod.", 1, "kȏd"),
        ("Skenirajte bar kod.", 2, "kȏd"), ("Bar kod proizvoda.", 1, "kȏd"),
        ("Skeniraj bar kod proizvoda.", 2, "kȏd"), ("Bar kod artikla nije ispravan.", 1, "kȏd"),
        ("Bar kod je oštećen.", 1, "kȏd"), ("Gdje je bar kod na kutiji?", 3, "kȏd"),
        ("Unesite bar kod knjige.", 2, "kȏd"), ("Aplikacija čita bar kod mlijeka.", 3, "kȏd"),
        ("Ne mogu pročitati bar kod računa.", 4, "kȏd"), ("Čitač za bar kod.", 3, "kȏd"), ("QR kod.", 2, "kȏd"),
        ("Skenirajte QR kod s ekrana.", 3, "kȏd"), ("QR kod računa.", 2, "kȏd"), ("QR kod ulaza.", 2, "kȏd"),
        ("Otvori QR kod stranice.", 3, "kȏd"), ("PIN kod.", 1, "kȏd"), ("Unesite PIN kod.", 2, "kȏd"),
        ("Zaboravio sam PIN kod kartice.", 3, "kȏd"), ("PIN kod mobitela je pogrešan.", 1, "kȏd"),
        ("PUK kod.", 1, "kȏd"), ("PUK kod kartice.", 1, "kȏd"), ("Upišite PUK kod SIM kartice.", 2, "kȏd"),
        ("Tri puta krivi PIN pa treba PUK kod.", 7, "kȏd"), ("Unesite PUK kod mobitela.", 2, "kȏd"),
        ("OTP kod banke stiže SMS-om.", 3, "kȏd"), ("CVV kod kartice je na poleđini.", 3, "kȏd"),
        ("SMS kod banke.", 3, "kȏd"), ("Pin kod kartice.", 1, "kȏd"), ("Puk kod kartice.", 1, "kȏd"),
        ("Prikaži bar koda.", 2, "kȏda"), ("Plaćanje bar kodom.", 2, "kȏdom"), ("Skeniraj barkod.", 1, "bȁrkod"),
        ("Barkodovi proizvoda.", 0, "bȁrkodovi"), ("Izbjegava me u širokom luku.", 4, "lúku"),
        ("Zaobišli smo ga u velikom luku.", 5, "lúku"), ("Homeopatski pripravak od luka.", 3, "lȕka"),
        ("Ljuske od luka.", 2, "lȕka"), ("Plačem zbog luka.", 2, "lȕka"), ("Svađe zbog luka i marina.", 2, "lúka"),
        ("Slojevit je poput luka.", 3, "lȕka"), ("Hodamo po polju i šumi.", 4, "šȕmi"),
        ("Vjetar puše i šumi.", 3, "šúmi"), ("Meso u crvenom luku.", 3, "lȕku"),
        ("Živi blizu šuma i livada.", 2, "šȗma"), ("Smradom od luka punila je autobus.", 2, "lȕka"),
        ("Nakon skretanja šuma postaje gušća.", 2, "šȕma"), ("Taj dan šuma je bila tiha.", 2, "šȕma"),
        ("Cijeli dan šuma miriše na bor.", 2, "šȕma"), ("Iza ograde šuma počinje.", 2, "šȕma"),
        ("Ujutro šuma miriše.", 1, "šȕma"), ("Je li ovo šuma?", 3, "šȕma"), ("Mirna šuma i bistri potok.", 1, "šȕma"),
        ("Nakon kiše šuma oživi.", 2, "šȕma"), ("Tamo gdje je bila šuma sada je parking.", 4, "šȕma"),
        ("U zvučnicima se čula šuma i ptice.", 4, "šȕma"), ("Noću je šuma puna zvukova.", 2, "šȕma"),
        ("Hoće li nova šuma narasti?", 3, "šȕma"), ("Zbog krčenja šuma nastaju poplave.", 2, "šȗma"),
        ("Nakon uništavanja šuma klizi tlo.", 2, "šȗma"), ("Protestirali su protiv sječe šuma.", 4, "šȗma"),
        ("Svjetski dan šuma.", 2, "šȗma"), ("Ima li šuma na snimci?", 2, "šȗma"), ("Bez dodatnog šuma.", 2, "šȗma"),
        ("Snimanje bez šuma.", 2, "šȗma"), ("Hodali smo šumom i slušali ptice.", 2, "šȕmom"),
        ("Upravlja državnom šumom.", 2, "šȕmom"), ("Glas odjekuje šumom.", 2, "šȕmom"),
        ("Put vodi šumom do jezera.", 2, "šȕmom"), ("S gustom šumom iza kuće.", 2, "šȕmom"),
        ("Povezao se s jakim šumom na liniji.", 4, "šȗmom"), ("Bori se sa šumom u glavi.", 3, "šȗmom"),
        ("Uz tihim šumom praćenu glazbu.", 2, "šȗmom"), ("Medvjedi u šumi spavaju.", 2, "šȕmi"),
        ("Kuća u hrastovoj šumi.", 3, "šȕmi"), ("Mir vlada u šumi.", 3, "šȕmi"),
        ("Pokraj ceste i u šumi.", 4, "šȕmi"), ("Vraćamo se u šumi izgubljeni.", 3, "šȕmi"),
        ("Tko živi u toj šumi?", 4, "šȕmi"), ("Šumi prijeti požar.", 0, "šȕmi"),
        ("Rijeka tiho šumi u noći.", 2, "šúmi"), ("Čuješ li kako trava šumi?", 4, "šúmi"),
        ("Moj stari radio šumi.", 3, "šúmi"), ("Ventilator u sobi šumi cijelu noć.", 3, "šúmi"),
        ("Vani šumi kiša.", 1, "šúmi"), ("Ovaj stroj šumi.", 2, "šúmi"), ("Duboke šume Gorskog kotara.", 1, "šȕme"),
        ("Zbog požara šume nestaju.", 2, "šȕme"), ("U srcu šume.", 2, "šȕme"),
        ("Usred šume stoji koliba.", 1, "šȕme"), ("Prošetaj do šume na brdu.", 2, "šȕme"),
        ("Stabla šume.", 1, "šȕme"), ("Oko rijeke su šume.", 3, "šȕme"), ("Ujutro luka miriše na sol.", 1, "lúka"),
        ("Italija ima puno luka.", 3, "lúka"), ("Stara luka poznata je po ribi i maslinovom ulju.", 1, "lúka"),
        ("Ova luka je mala.", 1, "lúka"), ("Naša luka nema restorana.", 1, "lúka"), ("Gdje je luka?", 2, "lúka"),
        ("Grčka ima mnogo luka na otocima.", 3, "lúka"), ("Koliko luka posjećuje kruzer?", 1, "lúka"),
        ("Nova luka vrvi od turista.", 1, "lúka"), ("Najljepša luka Jadrana.", 1, "lúka"),
        ("Je li ovo luka ili marina?", 3, "lúka"), ("Pet malih luka.", 2, "lúka"), ("Uz cestu je luka.", 3, "lúka"),
        ("U restoranu na moru jeli smo salatu od luka.", 8, "lȕka"), ("Na brodu smo kuhali juhu od luka.", 6, "lȕka"),
        ("Miris luka je jak.", 1, "lȕka"), ("Nemoj stavljati luka u burger.", 2, "lȕka"),
        ("Je li ovo juha od luka?", 5, "lȕka"), ("Trebaš glavicu luka i malo ulja.", 2, "lȕka"),
        ("Pola kile luka.", 2, "lȕka"), ("Želim hamburger bez luka i rajčice.", 3, "lȕka"),
        ("Kolutovi luka u tijestu.", 1, "lȕka"), ("Skuhala je grah s puno luka.", 5, "lȕka"),
        ("Popržite malo luka.", 2, "lȕka"), ("Ne volim okus luka.", 3, "lȕka"),
        ("Kupila sam vrećicu luka na tržnici.", 3, "lȕka"), ("Šećem lukom i gledam brodove.", 1, "lúkom"),
        ("Zadovoljni smo novom lukom.", 3, "lúkom"), ("Između otoka i kopna nad lukom kruže galebovi.", 5, "lúkom"),
        ("Policija je pretražila teretni brod pred lukom.", 6, "lúkom"), ("Bavi se lukom i terminalom.", 2, "lúkom"),
        ("Jaja s lukom i slaninom.", 2, "lȕkom"), ("Napuni papriku mesom i lukom.", 4, "lȕkom"),
        ("Kruh namazan mašću i lukom.", 4, "lȕkom"), ("Sendvič na brodu bio je s lukom.", 6, "lȕkom"),
        ("Jesi li za pizzu s lukom?", 5, "lȕkom"), ("Riba s lukom i limunom.", 2, "lȕkom"),
        ("Kruzer je uplovio u dubrovačku luku.", 5, "lȗku"), ("Vidimo luku iz sobe.", 1, "lȗku"),
        ("Kako doći u zračnu luku?", 4, "lȗku"), ("Prodaju luku privatnicima.", 1, "lȗku"),
        ("Hranu istovaraju u luku.", 3, "lȗku"), ("Idemo na luku po rođake.", 2, "lȗku"),
        ("Napustili su luku prije oluje.", 2, "lȗku"), ("Bar kod na računu.", 1, "kȏd"),
        ("Ova blagajna ne čita bar kod mlijeka.", 5, "kȏd"), ("Zalijepite bar kod na paket.", 2, "kȏd"),
        ("Prvo skenirajte QR kod na stolu.", 4, "kȏd"), ("QR kod restorana je na stolu.", 2, "kȏd"),
        ("Jesi li dobio PIN kod?", 4, "kȏd"), ("Banka mi je poslala PIN kod poštom.", 5, "kȏd"),
        ("Kod mi nije stigao.", 0, "kȏd"), ("Pošalji mi kod čim stigneš.", 2, "kȏd"),
        ("Unesite kod iz poruke.", 1, "kȏd"), ("Upišite PIN kod kreditne kartice.", 2, "kȏd"),
        ("Tvoj PUK kod piše na kartici.", 2, "kȏd"), ("Luk i strijela.", 0, "lȗk"),
        ("Robin Hood nateže luk i strijelu.", 3, "lȗk"), ("Kameni luk iznad ulaza.", 1, "lȗk"),
        ("Volim luk i češnjak.", 1, "lȕk"), ("Nareži luk.", 1, "lȕk"), ("Crveni luk.", 1, "lȕk"),
        ("Mladi luk iz vrta.", 1, "lȕk"), ("Crni luk.", 1, "lȕk"), ("Trčim šumom.", 1, "šȕmom"),
        ("Jurim šumom na biciklu.", 1, "šȕmom"), ("Pošalji kod ponovno.", 1, "kȏd"),
        ("Mesa i luka ima dosta.", 2, "lȕka"), ("Zvuk je popraćen jakim šumom.", 4, "šȗmom"),
        ("Vidim šumu i lovim šumom zeca.", 4, "šȕmom"),
    ];
    // The preposition kod leans on the word after it
    #[rustfmt::skip]
    let leaning: &[(&str, u16)] = &[
        ("Bio sam kod doktora.", 2), ("Ostani bar kod kuće.", 2), ("Bar kod nas ima mjesta.", 1),
        ("Bar kod Ane je mirno.", 1), ("Bar kod roditelja možeš spavati.", 1), ("Idemo u bar kod plaže.", 3),
        ("Našli smo se u bar kod kolodvora.", 5), ("Bar kod mora radi do ponoći.", 1), ("Kafić i bar kod crkve.", 3),
        ("Navrati bar kod bake.", 2), ("Bar kod djece to nije tako.", 1), ("Vojni puk kod Vukovara.", 2),
        ("Ostavi ključ kod susjeda.", 2), ("Bar kod prijatelja se možeš opustiti.", 1),
        ("Bar kod kuće sam miran.", 1), ("Nađemo se u bar kod plaže.", 4), ("Bio je bar kod nas pristojan.", 3),
        ("Kupi kruh kod pekara.", 2), ("Ručali smo kod mame.", 2), ("Kod više ljudi se pojavio isti problem.", 0),
        ("Unesi stvari kod susjeda.", 2), ("Bar kod Marka uvijek ima hrane.", 1), ("Kod zubara sam u pet.", 0),
        ("Našli smo se kod luke.", 3), ("Prespavat ću kod prijatelja.", 2), ("Kod jela pazi na sol.", 0),
        ("Kod mnogih pacijenata nema simptoma.", 0), ("Kod ručno izrađenih predmeta moguća su odstupanja.", 0),
        ("Kod ponovno izabranih zastupnika nema promjena.", 0),
    ];
    #[rustfmt::skip]
    let words = [
        "šúmiti", "šúmim", "šúmimo", "šúmite", "šúmio", "šúmila", "šúmilo", "šúmjeti", "šúmjela", "šúmjelo", "šúmeći",
        "šúmljenje", "zašúmiti", "zašúmjeti", "zašúmi", "zašúmjelo", "prošúmi", "prošúmio", "šúmovi", "šúmove",
        "šúmova", "šúmovima", "šȗman", "šȗmni", "šȗmna", "šumárak", "šumárka", "šumárci", "šùmaraka", "šȕmor",
        "šȕmora", "šumòriti", "šumòrio", "šùmore", "bȁrkod", "bȁrkoda", "bȁrkodom", "bȁrkodovi", "lúka",
        "lúke", "lúci", "lúkom", "lúkama", "lúkin", "šȕma", "šȕme", "šȕmama", "šȕmski",
    ];
    let clause = |frontend: &Frontend, text: &str| read(frontend, text.trim_end_matches(['.', '?', '!']));
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for marked in words {
            let plain: String = marked.chars().map(unmarked).collect();
            assert_eq!(
                stress_of(&read(&frontend, &plain), 0),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {plain}"
            );
        }
        for &(text, word, marked) in cases {
            let wanted = stress_of(&read(&frontend, marked), 0);
            assert_eq!(wanted.len(), 1, "{marked}");
            assert_eq!(stress_of(&clause(&frontend, text), word), wanted, "{language:?} {text}");
        }
        for &(text, word) in leaning {
            assert_eq!(stress_of(&clause(&frontend, text), word), [], "{language:?} {text}");
        }
    }
}

/// Napravio sam to sam (ISSUES.md I-190): behind the auxiliary the second sam is alone, sâm;
/// not the auxiliary of a second statement.
#[test]
fn the_second_sam_of_a_clause_is_alone() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, bool)] = &[
        ("Napravio sam to sam", 3, true), ("Uvijek sam bio sam", 3, true), ("Sve sam napravio sam", 3, true),
        ("Jučer sam ručao sam", 3, true), ("Došao sam kući sam", 3, true),
        ("Napravio sam to sam", 1, false), ("Bio sam tu i još sam", 5, false), ("Bolestan sam i zaljubljen sam", 4, false),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for &(text, word, alone) in cases {
            let vowels = word_nuclei(&read(&frontend, text), word);
            assert_eq!(stressed_count(&vowels) > 0, alone, "{language:?} {text} {word}");
        }
    }
}

/// Three letters in capitals with an r between two consonants are a word only where the
/// language has it: CRM, DRM, CRC, SRT, HRK are spelled, TRG, KRV, VRH are read (ISSUES.md
/// I-260).
#[test]
fn abbreviations_with_an_r_between_consonants_are_spelled() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let frontend = Frontend::new(language);
        for text in ["CRM", "DRM", "CRC", "SRT", "HRK", "CRL"] {
            // The names of three letters have five sounds and more
            assert!(read(&frontend, text).phones.len() > 4, "{language:?} {text}");
        }
        for text in ["TRG", "VRH", "VRT", "KRK", "SRP"] {
            assert_eq!(
                read(&frontend, text).phones,
                read(&frontend, &text.to_lowercase()).phones,
                "{language:?} {text}"
            );
        }
    }
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        assert_eq!(read(&frontend, "MRŠ").phones, read(&frontend, "mrš").phones, "{language:?}");
        // politika.rs: the letters, as in capitals
        assert_eq!(read(&frontend, "rs").phones, read(&frontend, "RS").phones, "{language:?}");
    }
}

/// Je l' dolaziš?: the l is li without its vowel and no letter with a name (ISSUES.md I-261).
#[test]
fn the_elided_li_is_no_letter() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let sounds = |text: &str| read(&frontend, text).phones.iter().map(|phone| phone.ph).collect::<Vec<_>>();
        assert_eq!(sounds("Je l' dolaziš"), sounds("Jel dolaziš"));
        assert_eq!(sounds("Da l’ zna"), sounds("Dal zna"));
        // The letter itself and names keep theirs
        assert_eq!(sounds("slovo l"), sounds("slovo el"));
        assert!(sounds("L'Oréal").starts_with(&[Ph::L, Ph::O]));
    }
}

/// Behind li a question word opens a clause of its own, and the word before li has the peak,
/// also where it is a verb with its ne (ISSUES.md I-299).
#[test]
fn a_question_with_li_asks_for_yes_or_no() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let ask = |text: &str| frontend.process(&chars(text), Punctuation::Question, false);
        for text in ["Znaš li gdje je ključ", "Da li znaš gdje je", "Je li to tko zna", "Da l' znaš gdje je"] {
            assert_eq!((ask(text).kind, ask(text).focus_word), (ClauseKind::YesNoQuestion, 0), "{text}");
        }
        // Je l' is jel: one word, with its melody (the maintainer, 2026-12-29; I-326)
        for (apart, joined) in [
            ("Je l' dolaziš", "Jel dolaziš"),
            ("Je l’ znaš gdje je", "Jel znaš gdje je"),
            ("Je l' to tko zna", "Jel to tko zna"),
            ("JE L' DOLAZIŠ", "JEL DOLAZIŠ"),
        ] {
            let (apart, joined) = (ask(apart), ask(joined));
            assert_eq!(apart.kind, ClauseKind::YesNoQuestion);
            assert_eq!((apart.kind, apart.focus_word), (joined.kind, joined.focus_word));
            let sound = |utt: &Utterance| {
                utt.phones.iter().map(|p| (p.ph, p.stressed, p.accent, p.prominence, p.word)).collect::<Vec<_>>()
            };
            assert_eq!(sound(&apart), sound(&joined));
        }
        for text in ["Gdje li je ključ", "Tko zna gdje je", "Kako si"] {
            assert_eq!(ask(text).kind, ClauseKind::WhQuestion, "{text}");
        }
        let denied = ask("Ne zna li on to");
        assert_eq!(denied.focus_word, 0);
        assert!(denied.phones.iter().any(|phone| i32::from(phone.word) == denied.focus_word && phone.stressed));
    }
}

/// n + j and d + ž across the parts of a word are two sounds each (ISSUES.md I-301).
#[test]
fn injektor_and_podzanr_have_two_consonants_in_the_middle() {
    let frontend = Frontend::new(Language::Croatian);
    let has = |text: &str, ph: Ph| read(&frontend, text).phones.iter().any(|phone| phone.ph == ph);
    for text in ["injektor", "injektirati", "injekcija", "konjektura"] {
        assert!(!has(text, Ph::Nj) && has(text, Ph::J), "{text}");
    }
    for text in ["podžanr", "podžargon", "nadžbukna", "odžaliti", "odžvakati"] {
        assert!(!has(text, Ph::Dzh) && has(text, Ph::Zh), "{text}");
    }
    assert!(has("odžak", Ph::Dzh) && has("knjiga", Ph::Nj));
}

/// A screen reader's item behind another one is read as it is alone: a preposition, a command
/// (ISSUES.md I-269). Three blanks stand between two items of NVDA's.
#[test]
fn an_item_of_a_screen_reader_opens_a_sentence() {
    let frontend = Frontend::new(Language::Croatian);
    let sounds = |text: &str| {
        let sound = |phone: &Phone| (phone.ph, phone.stressed, phone.accent, phone.is_long);
        read(&frontend, text).phones.iter().map(sound).collect::<Vec<_>>()
    };
    for (role, name) in [("gumb", "Zatvori"), ("gumb", "Uredi"), ("poveznica", "K moru"), ("gumb", "S popisa")] {
        let together = sounds(&format!("{role}   {name}"));
        assert_eq!(together[sounds(role).len()..], sounds(name)[..], "{role} {name}");
    }
    // One blank: the name of a button inside a sentence, as before
    assert_ne!(sounds("gumb Zatvori")[sounds("gumb").len()..], sounds("Zatvori")[..]);
    // An item of one letter is that letter, whatever stands in the next one, and a sentence that
    // goes on in small letters behind a link is no command
    for (letter, next) in [("S", "nije označeno"), ("K", "poveznica   L")] {
        let vowels = word_nuclei(&read(&frontend, &format!("vitamin   {letter}   {next}")), 1);
        assert!(vowels.len() == 1 && vowels[0].stressed, "{letter}");
    }
    // A small one is the preposition it is without the border, which is also where a link
    // begins inside a sentence
    let letters = |language: Language, text: &str| {
        read(&Frontend::new(language), text).phones.iter().map(|phone| phone.ph).collect::<Vec<_>>()
    };
    for (language, text) in [
        (Language::Croatian, "u suradnji s   Hrvatskim savezom"),
        (Language::Croatian, "u suradnji s   poveznica   Hrvatskim savezom"),
        (Language::Croatian, "idemo k   poveznica   moru"),
        (Language::Serbian, "razgovor   s   poveznica   Anom"),
        (Language::Slovenian, "knjiga v   povezava   knjižnici"),
        (Language::Slovenian, "v sodelovanju z   Zvezo slepih"),
    ] {
        assert_eq!(letters(language, text), letters(language, &text.replace("   ", " ")), "{text}");
    }
    let continued = sounds("možda druga   poveznica   aplikacija   koristi datoteku");
    assert_eq!(continued[continued.len() - sounds("koristi datoteku").len()..].len(), sounds("koristi datoteku").len());
    let verb =
        |text: &str| read(&frontend, text).phones.iter().filter(|p| p.nucleus).map(|p| p.stressed).collect::<Vec<_>>();
    let in_items = verb("druga   poveznica   aplikacija   koristi datoteku");
    assert_eq!(in_items, verb("druga poveznica aplikacija koristi datoteku"));
}

/// The prepositions s and k before the sound they are themselves: with their vowel in Croatian,
/// Serbian and Bosnian, as one long consonant in Slovenian and wherever a preposition ends in
/// it. They were not heard at all: porasla s 17 na 18 eura was porasla 17 na 18 (ISSUES.md
/// I-315).
#[test]
fn a_preposition_is_not_lost_in_the_consonant_behind_it() {
    let heard = |frontend: &Frontend, text: &str| {
        let sound = |phone: &Phone| (phone.ph, phone.is_long, phone.stressed);
        read(frontend, text).phones.iter().map(sound).collect::<Vec<_>>()
    };
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for (written, spoken) in [
            ("porasla s sedamnaest na osamnaest", "porasla sa sedamnaest na osamnaest"),
            ("Razgovaram s ženom", "Razgovaram sa ženom"),
            ("s šest ljudi", "sa šest ljudi"),
            ("S sestrom", "Sa sestrom"),
            ("idemo k kući", "idemo ka kući"),
            ("k gradu", "ka gradu"),
        ] {
            assert_eq!(heard(&frontend, written), heard(&frontend, spoken), "{written}");
        }
        for (one, other) in [
            ("iz sela", "i sela"),
            ("pod tim uvjetima", "po tim uvjetima"),
            ("bez soli", "be soli"),
            ("od toga", "o toga"),
        ] {
            assert_ne!(heard(&frontend, one), heard(&frontend, other), "{one}");
        }
        // Nothing else gets a vowel, and a letter stays a letter
        assert_ne!(heard(&frontend, "s mora"), heard(&frontend, "sa mora"));
        assert_ne!(heard(&frontend, "Mercedes S sivi"), heard(&frontend, "Mercedes sa sivi"));
    }
    let slovenian = Frontend::new(Language::Slovenian);
    for (one, other) in
        [("izberi s seznama", "izberi seznama"), ("k kolegu", "kolegu"), ("pod tem imenom", "po tem imenom")]
    {
        assert_ne!(heard(&slovenian, one), heard(&slovenian, other), "{one}");
        assert!(heard(&slovenian, one).iter().any(|&(ph, long, _)| long && ph.is_obstruent()), "{one}");
    }
    // The z of z ženo and the s of s šolo stay before the ž and the š, each short (the tester,
    // 2026-12-30: one long ž was heard as a doubled ž; ISSUES.md I-328)
    for (text, first, second) in [
        ("z ženo", Ph::Z, Ph::Zh),
        ("z že obstoječim", Ph::Z, Ph::Zh),
        ("s šolo", Ph::S, Ph::Sh),
        ("iz šole", Ph::S, Ph::Sh),
    ] {
        let phones = read(&slovenian, text).phones;
        let at = phones.iter().position(|phone| phone.ph == second).unwrap_or_else(|| panic!("{text}"));
        assert!(at > 0 && phones[at - 1].ph == first && !phones[at].is_long, "{text}");
    }
    // The long t of pod tem and pod tim begins with the voice of the d
    let croatian = Frontend::new(Language::Croatian);
    for (frontend, text, voiced) in [
        (&slovenian, "pod tem imenom", true),
        (&croatian, "pod tim uvjetima", true),
        (&slovenian, "k kolegu", false),
        (&croatian, "od doma", false),
        (&slovenian, "grad tukaj", false),
    ] {
        assert_eq!(read(frontend, text).phones.iter().any(|phone| phone.voiced_onset), voiced, "{text}");
    }
    // Every vowel that begins a letter of a Slovenian acronym begins anew: de-en-a
    let apart =
        |frontend: &Frontend, text: &str| read(frontend, text).phones.iter().filter(|phone| phone.letter_apart).count();
    assert_eq!((apart(&slovenian, "RNA"), apart(&slovenian, "NLP")), (2, 1));
    assert_eq!((apart(&slovenian, "Dober dan"), apart(&croatian, "RNA")), (0, 0));
}

/// The front ends rewrite x, q, w and y before they look a word up, and the user's entries
/// with them (ISSUES.md I-319).
#[test]
fn a_users_entry_with_a_foreign_letter_is_found() {
    let entries = r#"{"entries": [{"word": "Wikiped/i:ja"}, {"word": "Xiaom/i"}, {"word": "newslett/er|a|u|om"},
        {"word": "twitt/er*"}, {"word": "quin/oa"}, {"word": "Yaz/oo"}]}"#;
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let mut frontend = Frontend::new(language);
        let stressed = |frontend: &Frontend, text: &str| stressed_syllables(&read(frontend, text));
        let before = stressed(&frontend, "Wikipedija");
        frontend.set_user_lexicon(user(entries));
        for (text, syllable) in
            [("Wikipedija", 3), ("Xiaomi", 3), ("newslettera", 2), ("newsletterom", 2), ("Twittera", 1), ("Yazoo", 1)]
        {
            assert_eq!(stressed(&frontend, text), [syllable], "{language:?} {text}");
        }
        assert_ne!(before, stressed(&frontend, "Wikipedija"), "{language:?}");
    }
    let mut slovenian = Frontend::new(Language::Slovenian);
    for entry in ["wikipedijá", "Wikipedijá"] {
        slovenian.set_user_lexicon(user(&format!(r#"{{"entries": [{{"word": "{entry}", "language": "sl"}}]}}"#)));
        assert_eq!(stressed_syllables(&read(&slovenian, "wikipedija")), [4], "{entry}");
    }
}

/// Four and five letters in capitals with no vowel behind the first one or two are spelled,
/// unless they are a word (ISSUES.md I-316).
#[test]
fn abbreviations_that_begin_with_a_vowel_are_spelled() {
    let spelled =
        |frontend: &Frontend, text: &str| read(frontend, text).phones != read(frontend, &text.to_lowercase()).phones;
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let frontend = Frontend::new(language);
        for text in ["EBRD", "OECD", "UNDP", "ISBN", "ADSL", "ISDN", "UNHCR", "IPTV", "AACS"] {
            assert!(spelled(&frontend, text), "{language:?} {text}");
        }
        for text in
            ["OBRT", "AIDS", "OPREZ", "ISPIT", "AUTO", "IZLAZ", "ANDY", "APPS", "EARTH", "EAST", "OHHH", "UFFF", "AJJJ"]
        {
            assert!(!spelled(&frontend, text), "{language:?} {text}");
        }
    }
    let slovenian = Frontend::new(Language::Slovenian);
    for text in ["ODPRT", "UMRL", "OCVRT", "ENKRAT", "OBRV"] {
        assert!(!spelled(&slovenian, text), "{text}");
    }
    for text in ["USKRS", "ELTZ"] {
        assert!(!spelled(&Frontend::new(Language::Croatian), text), "{text}");
    }
}

/// The ije of prijemni, razvijen, Julijeta is two syllables and that of osmijeh, nijem, Srijem
/// one, the long jat (ISSUES.md I-317), and John and Mann have no syllable at their end (I-321).
#[test]
fn ije_is_one_syllable_only_where_it_is_jat() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let syllables = |text: &str| nuclei(&read(&frontend, text)).len();
        for (text, count) in [
            ("prijem", 2),
            ("prijemni", 3),
            ("prijemnik", 3),
            ("prijema", 3),
            ("Julijeta", 4),
            ("Vilijema", 4),
            ("oficijelno", 5),
            ("obavijen", 4),
            ("razvijena", 4),
            ("najrazvijeniji", 6),
            ("novorazvijene", 6),
            ("Antonijete", 5),
            ("hacijenda", 4),
            ("Denijela", 4),
            // jat
            ("gluvonijem", 3),
            ("osmijeh", 2),
            ("podsmijeh", 2),
            ("nijem", 1),
            ("nijemo", 2),
            ("Srijem", 1),
            ("trijem", 1),
            ("donijete", 3),
            ("vijenac", 2),
            ("prvijenca", 3),
            ("naprijed", 2),
            // the verbs and comparatives
            ("pijem", 2),
            ("ranijem", 3),
            ("starijeg", 3),
            ("John", 1),
            ("Johann", 2),
            ("Mann", 1),
            ("Kohl", 1),
            ("bicikl", 3),
            ("njutn", 2),
        ] {
            assert_eq!(syllables(text), count, "{language:?} {text}");
        }
    }
    // A made-up word is read at once
    let long = format!("{}bvijen", "us".repeat(40));
    assert!(!read(&Frontend::new(Language::Croatian), &long).phones.is_empty());
}

/// s and k lean on a small word that prepositions stand before, a capital vowel in a clause is
/// a letter, and hm is a hum (ISSUES.md I-318, I-320, I-322).
#[test]
fn single_letters_and_small_words() {
    // The preposition is a consonant; the letter has the vowel of its name
    let first_word = |frontend: &Frontend, text: &str| word_nuclei(&read(frontend, text), 0).len();
    let prominence = |frontend: &Frontend, text: &str, word: u16| {
        read(frontend, text).phones.iter().filter(|phone| phone.word == word).map(|phone| phone.stressed).any(|it| it)
    };
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        // (marks of emphasis and the hyphen of a list say nothing of the letter)
        for text in [
            "s te strane",
            "S te strane",
            "s po dva komada",
            "s do sto ljudi",
            "s i bez vode",
            "**S druge strane** ne znam",
            "_s razlogom_",
            "-s mlijekom",
        ] {
            assert_eq!(first_word(&frontend, text), 0, "{language:?} {text}");
        }
        for text in ["S je slovo", "S i M", "»s« po dva", "s/te", "-s zamijeni", "S do XXL", "s te z", "k do m"] {
            assert!(prominence(&frontend, text, 0), "{language:?} {text}");
        }
        // A letter written on to a mark is a unit or an option
        assert!(prominence(&frontend, "pet m/s zbog vjetra", 2), "{language:?}");
        for (text, letter) in [
            ("Plan A nije uspio", true),
            ("Plan a nije uspio", false),
            ("Pritisnite O za otvaranje", true),
            ("Plan \"A\" nije uspio", true),
            ("Pritisnite „A“ za nastavak", true),
            ("Rekao 'A što ti misliš'", false),
            ("Pritisnite 'O' za otvaranje", true),
            ("Odaberite U redu", false),
            ("Odaberite O programu", false),
            ("Rat I Mir", false),
            ("RAT I MIR", false),
        ] {
            assert_eq!(prominence(&frontend, text, 1), letter, "{language:?} {text}");
        }
        assert_eq!(nuclei(&read(&frontend, "Hm")).len(), 1);
        assert_eq!(nuclei(&read(&frontend, "HM")).len(), 2);
        assert_eq!(nuclei(&read(&frontend, "Hm-hm")).len(), 2);
    }
    let slovenian = Frontend::new(Language::Slovenian);
    for text in ["z že obstoječim", "z le enim", "s po petimi", "z ali brez mleka"] {
        assert_eq!(first_word(&slovenian, text), 0, "{text}");
    }
    let plain = |text: &str| read(&slovenian, text).phones.iter().map(|phone| phone.ph).collect::<Vec<_>>();
    for text in ["**V soboto** bo koncert", "*V soboto* bo koncert"] {
        assert_eq!(plain(text), plain("V soboto bo koncert"), "{text}");
    }
    for (text, word) in [
        ("z na kvadrat", 0),
        ("H premakne kazalko", 0),
        ("K na naslednjo povezavo", 0),
        ("Pišemo s ali z", 1),
        ("A - Z po abecedi", 1),
    ] {
        assert!(prominence(&slovenian, text, word), "{text}");
    }
    assert_eq!((first_word(&slovenian, "h komu"), first_word(&slovenian, "H gospodu")), (0, 0));
    assert!(!prominence(&slovenian, "Ljubljana - V četrtek", 1));
    assert!(prominence(&slovenian, "Skupina A je redka", 1));
    assert!(prominence(&slovenian, "V je črka", 0));
}

/// kraj before what stands somewhere is the preposition, kr^aj: Kraj kuće je vrt (the
/// maintainer, 2026-12-29, ISSUES.md I-333); the noun is long.
#[test]
fn kraj_beside_a_place_is_the_preposition() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        let long = |text: &str| {
            let at = text.to_lowercase().split(' ').position(|word| word == "kraj").expect("kraj");
            read(&frontend, text).phones.iter().any(|p| usize::from(p.word) == at && p.nucleus && p.is_long)
        };
        for text in [
            "Kraj kuće je vrt",
            "Kraj stare kuće je vrt",
            "Kraj jezera stoji klupa",
            "Kraj mosta čeka auto",
            "Kraj ceste raste trava",
            "Sjedim kraj prozora",
            "Restoran kraj mora",
        ] {
            assert!(!long(text), "{language:?} {text}");
        }
        for text in [
            "Kraj priče je tužan",
            "Kraj škole je u lipnju",
            "Kraj puta je blizu",
            "Taj kraj kuće je hladan",
            "Drugi kraj mosta je srušen",
            "To je kraj mosta",
            "Znak označava kraj ceste",
            "Stražnji kraj ovog automobila je novi",
            "Donji kraj zida je mokar",
            "Dođi na kraj sela",
        ] {
            assert!(long(text), "{language:?} {text}");
        }
    }
}

/// The c of control, the key, is k in every form (the maintainer, 2026-12-29, ISSUES.md
/// I-334), and the word is no kontróla. Ctrl has its accent on a long second o (2026-12-30,
/// I-337).
#[test]
fn control_begins_with_k() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        let frontend = Frontend::new(language);
        for text in ["control", "Control", "CONTROL", "controla", "controlom", "Ctrl", "CTRL", "ctrl", "Ctrlom"] {
            let read = read(&frontend, text);
            let stressed = read.phones.iter().position(|phone| phone.stressed);
            let short = text.to_lowercase().starts_with("co");
            let expected = if short { (Ph::K, Some(1), false) } else { (Ph::K, Some(5), true) };
            assert_eq!((read.phones[0].ph, stressed, read.phones[5].is_long), expected, "{language:?} {text}");
        }
        assert_eq!(read(&frontend, "controler").phones[0].ph, Ph::C);
        let ctrl = |text: &str| read(&frontend, text).phones.iter().map(|phone| phone.ph).collect::<Vec<_>>();
        assert_eq!(ctrl("Ctrl"), ctrl("control"), "{language:?}");
        assert_eq!(ctrl("Pritisni Ctrl+C"), ctrl("Pritisni control+C"), "{language:?}");
        assert_eq!(read(&frontend, "kontrola").phones.iter().position(|phone| phone.stressed), Some(5));
    }
    // An entry of the user's for the word is still found
    let (lexicon, _) = UserLexicon::parse(r#"{ "entries": [{ "word": "contr'ol" }] }"#);
    let mut frontend = Frontend::new(Language::Croatian);
    frontend.set_user_lexicon(Some(lexicon));
    assert_eq!(read(&frontend, "Control").phones.iter().position(|phone| phone.stressed), Some(5));
}

/// A vowel letter that is a name behind a word begins anew: Plan A was heard as plaana (the
/// maintainer, 2026-12-29, ISSUES.md I-327).
#[test]
fn a_vowel_that_is_a_letter_stands_apart() {
    let frontend = Frontend::new(Language::Croatian);
    let apart = |text: &str| read(&frontend, text).phones.iter().filter(|phone| phone.letter_alone).count();
    for (text, count) in [
        ("Plan A nije uspio", 1),
        ("od A do Ž", 1),
        ("A nije uspio", 0),
        ("Ana i Ivan", 0),
        ("Plan a ne san", 0),
        ("SAD", 0),
        ("USB", 0),
    ] {
        assert_eq!(apart(text), count, "{text}");
    }
}

/// The accent queue of 30 December 2026 (ISSUES.md I-335): slova and nula are long only
/// in the genitive plural, and preskoči is the command but where the clause shows the
/// third person.
#[test]
fn letters_zeros_and_the_command_to_skip() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("do zadnjeg slova", 2, "slȍva"), ("Ne preskači slova", 2, "slȍva"), ("Nema prvog slova", 2, "slȍva"),
        ("ni slova", 1, "slȍva"), ("Slova su mala", 0, "slȍva"), ("Napiši dva slova", 2, "slȍva"),
        ("Koliko je slova", 2, "slȏva"), ("dovoljno slova", 1, "slȏva"), ("trideset slova", 1, "slȏva"),
        ("Puno slova", 1, "slȏva"), ("Veličina slova", 1, "slȏva"), ("velikih slova", 1, "slȏva"),
        ("Nula bodova", 0, "nȕla"), ("Koliko nula", 1, "nȗla"), ("Sa koliko nula", 2, "nȗla"),
        ("previše nula", 1, "nȗla"), ("šest nula", 1, "nȗla"), ("Pobijedili su šest nula", 3, "nȕla"),
        ("na broj nula devedeset osam", 2, "nȕla"), ("za sitnih nula zarez dva posto", 2, "nȕla"),
        ("Preskoči", 0, "preskòči"), ("Klikni preskoči", 1, "preskòči"), ("Preskoči ovo", 0, "preskòči"),
        ("On preskoči pjesmu", 1, "prèskoči"), ("Kad preskoči pjesmu", 1, "prèskoči"),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
    }
}

/// The second accent queue of 30 December 2026 (ISSUES.md I-339): the conjunction ȁli, krȁtko,
/// pȏl, half and the pole, with póla of the pole and pȍla, half, and tȇ, those, beside the
/// pronoun and the conjunction te.
#[test]
fn ali_kratko_pol_and_those() {
    #[rustfmt::skip]
    let cases: &[(&str, u16, &str)] = &[
        ("Ali on je tu", 0, "ȁli"), ("Došao je, ali kasno", 2, "ȁli"),
        ("kratko", 0, "krȁtko"), ("Kratko i jasno", 0, "krȁtko"), ("kraći put", 0, "krȁći"), ("kraće", 0, "krȁće"),
        ("Južni i sjeverni pol", 3, "pȏl"), ("Dva i pol metra", 2, "pȏl"), ("pol sata", 0, "pȏl"),
        ("Od sjevernog pola", 2, "póla"), ("Oba pola", 1, "póla"), ("Na polu je hladno", 1, "pólu"),
        ("Pola kruha", 0, "pȍla"), ("Pojeo je pola jabuke", 2, "pȍla"), ("polovi", 0, "pólovi"),
        ("Izgovaram te riječi", 1, "tȇ"), ("Radim te stvari", 1, "tȇ"), ("Te riječi su lijepe", 0, "tȇ"),
        ("iz te zemlje", 1, "tȇ"),
    ];
    for language in THREE {
        let frontend = Frontend::new(language);
        for &(text, word, marked) in cases {
            assert_eq!(
                stress_of(&read(&frontend, text), word),
                stress_of(&read(&frontend, marked), 0),
                "{language:?} {text}"
            );
        }
        let long = |text: &str| {
            let read = read(&frontend, text);
            read.phones.iter().any(|phone| phone.word == 1 && phone.stressed && phone.is_long)
        };
        for text in ["Volim te jako", "On te vidi", "Kruh te voda", "Vidim te"] {
            assert!(!long(text), "{language:?} {text}");
        }
    }
}
