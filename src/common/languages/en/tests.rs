//! Tests of the English front end: what each of the three accents makes of a
//! text, as the trace of `phones_of()` (the IPA, `ˈ` and `ˌ` before a
//! stressed syllable, `.` between syllables, `‖` between clauses).
//!
//! These are assertions about the engine's phones and stress, each row read
//! against the sources `docs/english.md` names for it. They say nothing about
//! how the audio sounds: that is for listeners.

use super::accent::Accent;
use super::{frontend, phones, phones_of, realization};
use crate::formant::phones::Ph;
use crate::formant::realization::{Part, Realization, Sound};
use crate::language::Language;
use crate::languages::Frontend;
use crate::prosody::ClauseKind;
use crate::text::frontend::UserLexicon;
use crate::text::{Frontend as _, Punctuation};

const US: Language = Language::EnglishUs;
const GB: Language = Language::EnglishGb;
const AU: Language = Language::EnglishAu;

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn said(text: &str, language: Language) -> String {
    phones_of(text, language).expect("an English locale")
}

/// Rows of (text, en-US, en-GB, en-AU).
fn check(rows: &[(&str, &str, &str, &str)]) {
    for &(text, us, gb, au) in rows {
        assert_eq!(said(text, US), us, "en-US: {text}");
        assert_eq!(said(text, GB), gb, "en-GB: {text}");
        assert_eq!(said(text, AU), au, "en-AU: {text}");
    }
}

/// Rows of two texts that are said the same way in every accent.
fn same(rows: &[(&str, &str)]) {
    for &(one, other) in rows {
        for language in Language::ENGLISH {
            assert_eq!(said(one, language), said(other, language), "{}: {one} / {other}", language.code());
        }
    }
}

#[test]
fn every_english_locale_reaches_its_own_rules_and_no_other_languages_phone() {
    let text = chars("The quick brown fox was far away, in the bath");
    let first_english = Ph::EnKit as usize;
    let mut traces = Vec::new();
    for language in Language::ENGLISH {
        let frontend = Frontend::new(language);
        let utterance = frontend.process(&text, Punctuation::Period, false);
        // Rendered by English's own realization, in this accent
        assert_eq!(utterance.realized_by, Some(language), "{}", language.code());
        assert!(!utterance.phones.is_empty());
        for phone in &utterance.phones {
            assert!(
                phone.ph == Ph::Sil || phone.ph as usize >= first_english,
                "{}: {:?} is no phone of English",
                language.code(),
                phone.ph
            );
        }
        // Letters are named whatever the spelling mode: English has no
        // letter sounds
        assert!(!frontend.letter_sounds());
        assert_eq!(
            frontend.process(&chars("b"), Punctuation::Period, true),
            frontend.process(&chars("b"), Punctuation::Period, false)
        );
        traces.push(said("The quick brown fox was far away, in the bath", language));
    }
    // Three accents, three readings
    assert!(traces[0] != traces[1] && traces[1] != traces[2] && traces[0] != traces[2], "{traces:?}");

    // And the other way: no other language gets an English phone or English's realization
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let utterance = Frontend::new(language).process(&text, Punctuation::Period, false);
        assert_eq!(utterance.realized_by, None, "{}", language.code());
        assert!(utterance.phones.iter().all(|phone| (phone.ph as usize) < first_english), "{}", language.code());
        assert_eq!(phones_of("far away", language), None);
    }
}

#[test]
fn r_after_a_vowel_is_american_and_links_in_british_and_australian() {
    check(&[
        ("car", "ˈkɑɹ", "ˈkɑː", "ˈkɐː"),
        ("hard", "ˈhɑɹd", "ˈhɑːd", "ˈhɐːd"),
        // The linking r before a vowel, and none before a consonant
        ("far away", "ˈfɑɹ ə.ˈweɪ", "ˈfɑːɹ ə.ˈweɪ", "ˈfɐːɹ ə.ˈwæɪ"),
        ("far from", "ˈfɑɹ ˈfɹʌm", "ˈfɑː ˈfɹɒm", "ˈfɐː ˈfɹɔm"),
        ("better off", "ˈbɛ.ɾɚ ˈɔf", "ˈbɛ.təɹ ˈɒf", "ˈbe.ɾəɹ ˈɔf"),
        // No r where the spelling has none
        ("law and order", "ˈlɔ ənd ˈɔɹ.ɾɚ", "ˈlɔː ənd ˈɔː.də", "ˈloː ənd ˈoː.ɾə"),
        (
            "the car is hard to start",
            "ðə ˈkɑɹ ɪz ˈhɑɹd tə ˈstɑɹt",
            "ðə ˈkɑːɹ ɪz ˈhɑːd tə ˈstɑːt",
            "ðə ˈkɐːɹ əz ˈhɐːd tə ˈstɐːt",
        ),
        ("near square cure", "ˈnɪɹ ˈskwɛɹ ˈkjʊɹ", "ˈnɪə ˈskwɛː ˈkjʊə", "ˈnɪə ˈskweː ˈkjʊə"),
    ]);
}

#[test]
fn the_vowels_of_the_lexical_sets_are_each_accents_own() {
    check(&[
        // BATH: the Australian dance, plant and chance keep the vowel of
        // TRAP, can't and aunt do not (`tools/english/accents.tsv`)
        ("bath dance can't", "ˈbæθ ˈdæns ˈkænt", "ˈbɑːθ ˈdɑːns ˈkɑːnt", "ˈbɐːθ ˈdæns ˈkɐːnt"),
        ("aunt plant chance", "ˈænt ˈplænt ˈtʃæns", "ˈɑːnt ˈplɑːnt ˈtʃɑːns", "ˈɐːnt ˈplænt ˈtʃæns"),
        ("goat", "ˈɡoʊt", "ˈɡəʊt", "ˈɡəʉt"),
        ("face", "ˈfeɪs", "ˈfeɪs", "ˈfæɪs"),
        ("price", "ˈpɹaɪs", "ˈpɹaɪs", "ˈpɹɑes"),
        ("trap lot strut", "ˈtɹæp ˈlɑt ˈstɹʌt", "ˈtɹap ˈlɒt ˈstɹʌt", "ˈtɹæp ˈlɔt ˈstɹɐt"),
        ("fleece goose choice", "ˈflis ˈɡus ˈtʃɔɪs", "ˈfliːs ˈɡuːs ˈtʃɔɪs", "ˈfliːs ˈɡʉːs ˈtʃoɪs"),
        ("happy comma letter", "ˈhæ.pi ˈkɑ.mə ˈlɛ.ɾɚ", "ˈha.pi ˈkɒ.mə ˈlɛ.tə", "ˈhæ.pi ˈkɔ.mə ˈle.ɾə"),
        // The j of new, tune, duty: not American
        ("new tune duty", "ˈnu ˈtun ˈdu.ɾi", "ˈnjuː ˈtjuːn ˈdjuː.ti", "ˈnjʉː ˈtjʉːn ˈdjʉː.ɾi"),
        // Words no set tells: each accent's own form
        (
            "tomato schedule either",
            "tə.ˈmeɪ.ˌɾoʊ ˈskɛ.dʒʊl ˈi.ðɚ",
            "tə.ˈmɑː.ˌtəʊ ˈʃɛ.dʒuːl ˈaɪ.ðə",
            "tə.ˈmɐː.ˌɾəʉ ˈʃe.dʒʉːl ˈɑe.ðə",
        ),
    ]);
}

#[test]
fn t_and_d_between_vowels_are_a_tap_in_american_and_australian() {
    check(&[
        ("ladder latter water", "ˈlæ.ɾɚ ˈlæ.ɾɚ ˈwɔ.ɾɚ", "ˈla.də ˈla.tə ˈwɔː.tə", "ˈlæ.ɾə ˈlæ.ɾə ˈwoː.ɾə"),
        ("better butter city", "ˈbɛ.ɾɚ ˈbʌ.ɾɚ ˈsɪ.ɾi", "ˈbɛ.tə ˈbʌ.tə ˈsɪ.ti", "ˈbe.ɾə ˈbɐ.ɾə ˈsɪ.ɾi"),
        ("bottle little", "ˈbɑ.ɾl̩ ˈlɪ.ɾl̩", "ˈbɒ.tl̩ ˈlɪ.tl̩", "ˈbɔ.ɾl̩ ˈlɪ.ɾl̩"),
        // Before a syllabic n the glottal stop, in all three
        ("button", "ˈbʌʔ.n̩", "ˈbʌʔ.n̩", "ˈbɐʔ.n̩"),
        // Across words
        ("get it", "ˈɡɛɾ ɪt", "ˈɡɛt ɪt", "ˈɡeɾ ət"),
        ("what a day", "ˈwʌɾ ə ˈdeɪ", "ˈwɒt ə ˈdeɪ", "ˈwɔɾ ə ˈdæɪ"),
        // Before the last vowel of tomato and photo, which is not reduced
        (
            "tomato potato photo",
            "tə.ˈmeɪ.ˌɾoʊ pə.ˈteɪ.ˌɾoʊ ˈfoʊ.ˌɾoʊ",
            "tə.ˈmɑː.ˌtəʊ pə.ˈteɪ.ˌtəʊ ˈfəʊ.ˌtəʊ",
            "tə.ˈmɐː.ˌɾəʉ pə.ˈtæɪ.ˌɾəʉ ˈfəʉ.ˌɾəʉ",
        ),
        // Never before a stressed vowel inside a word
        ("attack return", "ə.ˈtæk ɹɪ.ˈtɝn", "ə.ˈtak ɹɪ.ˈtɜːn", "ə.ˈtæk ɹə.ˈtɜːn"),
    ]);
}

#[test]
fn stress_moves_with_the_word_and_its_use() {
    check(&[
        // (the noun has the weak vowel of comma in American English and the
        // vowel of north in the British dictionaries, Britfone and Wiktionary)
        ("record the record", "ɹɪ.ˈkɔɹd ðə ˈɹɛ.kɚd", "ɹɪ.ˈkɔːd ðə ˈɹɛ.kɔːd", "ɹɪ.ˈkoːd ðə ˈɹe.koːd"),
        ("to record a record", "tə ɹɪ.ˈkɔɹɾ ə ˈɹɛ.kɚd", "tə ɹɪ.ˈkɔːd ə ˈɹɛ.kɔːd", "tə ɹɪ.ˈkoːɾ ə ˈɹe.koːd"),
        (
            "photograph photography",
            "ˈfoʊ.ɾə.ˌɡɹæf fə.ˈtɑ.ɡɹə.fi",
            "ˈfəʊ.tə.ˌɡɹɑːf fə.ˈtɒ.ɡɹə.fi",
            "ˈfəʉ.ɾə.ˌɡɹɐːf fə.ˈtɔ.ɡɹə.fi",
        ),
    ]);
}

#[test]
fn a_teen_number_is_stressed_on_teen_but_on_its_start_before_a_word_stressed_at_its_start() {
    // Wiktionary, "thirteen" to "nineteen" (`tools/english/accents.tsv`):
    // -teen "in most cases", the first syllable before a word stressed near
    // its first syllable; the -teen keeps its t and its full vowel
    check(&[
        ("she is fourteen", "ʃi ɪz ˌfɔɹ.ˈtin", "ʃi ɪz ˌfɔː.ˈtiːn", "ʃi əz ˌfoː.ˈtiːn"),
        ("fourteen people", "ˈfɔɹ.tin ˈpi.pl̩", "ˈfɔː.tiːn ˈpiː.pl̩", "ˈfoː.tiːn ˈpiː.pl̩"),
        ("fourteen percent", "ˌfɔɹ.ˈtin pɚ.ˈsɛnt", "ˌfɔː.ˈtiːn pə.ˈsɛnt", "ˌfoː.ˈtiːn pə.ˈsent"),
        ("eighteen of them", "ˌeɪ.ˈtin əv ðəm", "ˌeɪ.ˈtiːn əv ðəm", "ˌæɪ.ˈtiːn əv ðəm"),
        ("in 1984", "ɪn ˈnaɪn.tin ˈeɪ.ɾi ˈfɔɹ", "ɪn ˈnaɪn.tiːn ˈeɪ.ti ˈfɔː", "ən ˈnɑen.tiːn ˈæɪ.ɾi ˈfoː"),
        ("fifteen minutes", "ˈfɪf.tin ˈmɪ.nəts", "ˈfɪf.tiːn ˈmɪ.nɪts", "ˈfɪf.tiːn ˈmɪ.nəts"),
        // thirty has no stress on -ty, and the American tap
        ("thirty three", "ˈθɝ.ɾi ˈθɹi", "ˈθɜː.ti ˈθɹiː", "ˈθɜː.ɾi ˈθɹiː"),
    ]);
    same(&[("14 people", "fourteen people"), ("she is 14", "she is fourteen")]);
}

#[test]
fn a_word_has_one_main_stress_where_its_sources_put_it() {
    // CMUdict writes two in compounds and letter names; the one that stays
    // is the other sources' (`tools/english/lexicon.py`): Britfone's,
    // Wiktionary's, else the last. NVDA says "navigation" at every landmark
    check(&[
        ("navigation", "ˌnæ.və.ˈɡeɪ.ʃən", "ˌna.vɪ.ˈɡeɪ.ʃən", "ˌnæ.vɪ.ˈɡæɪ.ʃən"),
        ("baseball", "ˈbeɪs.ˌbɔl", "ˈbeɪs.ˌbɔːl", "ˈbæɪs.ˌboːl"),
        // (written small: in capitals TV is two letters, two words)
        ("tv", "ˌti.ˈvi", "ˌtiː.ˈviː", "ˌtiː.ˈviː"),
        ("outside", "ˌaʊt.ˈsaɪd", "ˌaʊt.ˈsaɪd", "ˌæɔt.ˈsɑed"),
        // and the vowel of happY at the end has none (CMUdict's IY2)
        ("company", "ˈkʌm.pə.ni", "ˈkʌm.pə.ni", "ˈkɐm.pə.ni"),
        // the American yod is gone before the main stress too
        ("tutorial", "tu.ˈtɔ.ɹi.əl", "tjuː.ˈtɔː.ɹi.əl", "tjʉː.ˈtoː.ɹi.əl"),
    ]);
    for language in Language::ENGLISH {
        let each = said("navigation engineering everyday", language);
        for word in each.split(' ') {
            assert_eq!(word.matches('ˈ').count(), 1, "{}: {word}", language.code());
        }
    }
}

#[test]
fn words_written_alike_are_told_apart_by_their_clause() {
    check(&[
        ("lead the way", "ˈlid ðə ˈweɪ", "ˈliːd ðə ˈweɪ", "ˈliːd ðə ˈwæɪ"),
        ("a lead pipe", "ə ˈlɛd ˈpaɪp", "ə ˈlɛd ˈpaɪp", "ə ˈled ˈpɑep"),
        ("a live show", "ə ˈlaɪv ˈʃoʊ", "ə ˈlaɪv ˈʃəʊ", "ə ˈlɑev ˈʃəʉ"),
        ("we live here", "wi ˈlɪv ˈhɪɹ", "wi ˈlɪv ˈhɪə", "wi ˈlɪv ˈhɪə"),
        ("made of lead", "ˈmeɪɾ əv ˈlɛd", "ˈmeɪd əv ˈlɛd", "ˈmæɪɾ əv ˈled"),
        ("the role of lead singer", "ðə ˈɹoʊl əv ˈlid ˈsɪŋ.ɚ", "ðə ˈɹəʊl əv ˈliːd ˈsɪŋ.ə", "ðə ˈɹəʉl əv ˈliːd ˈsɪŋ.ə"),
        ("I will read it", "aɪ wɪl ˈɹiɾ ɪt", "aɪ wɪl ˈɹiːd ɪt", "ɑe wəl ˈɹiːɾ ət"),
        ("I read it yesterday", "aɪ ˈɹɛɾ ɪt ˈjɛ.stɚ.ˌdeɪ", "aɪ ˈɹɛd ɪt ˈjɛ.stə.ˌdeɪ", "ɑe ˈɹeɾ ət ˈje.stə.ˌdæɪ"),
        ("She has read it", "ʃi həz ˈɹɛɾ ɪt", "ʃi həz ˈɹɛd ɪt", "ʃi həz ˈɹeɾ ət"),
        ("the wind blows", "ðə ˈwɪnd ˈbloʊz", "ðə ˈwɪnd ˈbləʊz", "ðə ˈwɪnd ˈbləʉz"),
        ("wind the clock", "ˈwaɪnd ðə ˈklɑk", "ˈwaɪnd ðə ˈklɒk", "ˈwɑend ðə ˈklɔk"),
        ("though through rough cough", "ˈðoʊ ˈθɹu ˈɹʌf ˈkɔf", "ˈðəʊ ˈθɹuː ˈɹʌf ˈkɒf", "ˈðəʉ ˈθɹʉː ˈɹɐf ˈkɔf"),
    ]);
}

#[test]
fn to_can_and_the_are_weak_where_they_lean_on_a_word() {
    check(&[
        // to: a schwa before a consonant, its vowel before a vowel
        ("I want to go", "aɪ ˈwɑnt tə ˈɡoʊ", "aɪ ˈwɒnt tə ˈɡəʊ", "ɑe ˈwɔnt tə ˈɡəʉ"),
        ("I want to eat", "aɪ ˈwɑnt tu ˈit", "aɪ ˈwɒnt tuː ˈiːt", "ɑe ˈwɔnt tʉː ˈiːt"),
        // can: weak before its verb, strong where the clause ends on it
        ("I can go", "aɪ kən ˈɡoʊ", "aɪ kən ˈɡəʊ", "ɑe kən ˈɡəʉ"),
        ("Yes, I can.", "ˈjɛs ‖ aɪ ˈkæn", "ˈjɛs ‖ aɪ ˈkan", "ˈjes ‖ ɑe ˈkæn"),
        ("fish and chips", "ˈfɪʃ ən ˈtʃɪps", "ˈfɪʃ ən ˈtʃɪps", "ˈfɪʃ ən ˈtʃɪps"),
        ("the apple", "ði ˈæ.pl̩", "ði ˈa.pl̩", "ði ˈæ.pl̩"),
        ("the car", "ðə ˈkɑɹ", "ðə ˈkɑː", "ðə ˈkɐː"),
    ]);
}

#[test]
fn a_token_in_mixed_case_is_said_as_its_parts_written_apart() {
    same(&[
        ("BVIAccessibility", "B V I accessibility"),
        ("bviAccessibility", "B V I accessibility"),
        ("camelCase", "camel case"),
        ("screenReaderSettings", "screen reader settings"),
        ("NVDASettings", "N V D A settings"),
        ("XMLHttpRequest", "X M L H T T P request"),
        ("XMLHTTPRequest", "X M L H T T P request"),
        ("screenReader", "screen reader"),
        ("ScreenReader", "screen reader"),
        ("PDFViewer", "P D F viewer"),
        ("exportPDF", "export P D F"),
        ("parseHTTPHeader", "parse H T T P header"),
        ("NASAResearch", "NASA research"),
        ("HTML5Parser", "H T M L five parser"),
        ("NVDA_settings", "N V D A settings"),
        ("SAVE NOW", "save now"),
    ]);
    check(&[
        ("iPhone", "ˈaɪ ˈfoʊn", "ˈaɪ ˈfəʊn", "ˈɑe ˈfəʉn"),
        ("macOS", "ˈmæk ˈoʊ ˈɛs", "ˈmak ˈəʊ ˈɛs", "ˈmæk ˈəʉ ˈes"),
        ("eBay", "ˈi ˈbeɪ", "ˈiː ˈbeɪ", "ˈiː ˈbæɪ"),
        ("IPv6Address", "ˌaɪ.ˈpi ˈvi ˈsɪks ˈæ.ˌdɹɛs", "ˌaɪ.ˈpiː ˈviː ˈsɪks ə.ˈdɹɛs", "ˌɑe.ˈpiː ˈviː ˈsɪks ə.ˈdɹes"),
        // Capitals are letters, small letters the word
        ("US", "ˈju ˈɛs", "ˈjuː ˈɛs", "ˈjʉː ˈes"),
        ("us", "ˈʌs", "ˈʌs", "ˈɐs"),
        ("IT", "ˈaɪ ˈti", "ˈaɪ ˈtiː", "ˈɑe ˈtiː"),
        ("it", "ˈɪt", "ˈɪt", "ˈɪt"),
    ]);
    // HTTP is letter by letter
    assert!(said("XMLHttpRequest", US).starts_with("ˈɛks ˈɛm ˈɛl ˈeɪtʃ ˈti ˈti ˈpi "));
}

#[test]
fn letters_written_one_by_one_are_letters() {
    check(&[
        ("Z", "ˈzi", "ˈzɛd", "ˈzed"),
        ("z", "ˈzi", "ˈzɛd", "ˈzed"),
        ("A B C", "ˈeɪ ˈbi ˈsi", "ˈeɪ ˈbiː ˈsiː", "ˈæɪ ˈbiː ˈsiː"),
        ("B V I", "ˈbi ˈvi ˈaɪ", "ˈbiː ˈviː ˈaɪ", "ˈbiː ˈviː ˈɑe"),
        ("x y z", "ˈɛks ˈwaɪ ˈzi", "ˈɛks ˈwaɪ ˈzɛd", "ˈeks ˈwɑe ˈzed"),
    ]);
    same(&[("a b c", "A B C"), ("A B", "a b")]);
    // The article and the pronoun stay what they are
    for language in Language::ENGLISH {
        assert!(said("I got a B", language).contains(" ə ˈbi"), "{}", language.code());
        assert!(said("A cat", language).starts_with("ə "), "{}", language.code());
        assert!(said("Am I a fool", language).contains(" ə "), "{}", language.code());
    }
}

#[test]
fn a_word_in_no_dictionary_is_read_as_a_word() {
    // Two words of the lexicon written as one: the first carries the stress
    check(&[("touchscreen", "ˈtʌtʃ.ˌskɹin", "ˈtʌtʃ.ˌskɹiːn", "ˈtɐtʃ.ˌskɹiːn")]);
    for language in Language::ENGLISH {
        // The letter-to-sound rules: one word with one main stress, and no
        // stress on -ing
        for word in ["blorfing", "quibbleton", "zyntax", "Hrvoje", "Tbilisi"] {
            let trace = said(word, language);
            assert!(!trace.contains(' '), "{}: {word} is spelled: {trace}", language.code());
            assert_eq!(trace.matches('ˈ').count(), 1, "{}: {word}: {trace}", language.code());
        }
        assert!(said("blorfing", language).starts_with('ˈ'), "{}", language.code());
        // Letters without a vowel are spelled
        assert_eq!(said("nvda", language), said("N V D A", language));
        assert_eq!(said("mkdir", language).matches(' ').count(), 4);
    }
}

#[test]
fn the_users_own_word_is_said_in_the_accents_it_names() {
    let json = r#"{ "entries": [
        { "word": "tomato=t'omet@", "language": "en_gb" },
        { "word": "the=D'i", "language": "en" }
    ] }"#;
    let (lexicon, report) = UserLexicon::parse(json);
    assert_eq!((report.words, report.rejected), (2, 0), "{}", report.first_error);
    let read = |accent: Accent, user: Option<&UserLexicon>| {
        frontend::trace(&frontend::process(&chars("the tomato"), Punctuation::Period, accent, false, user), accent)
    };
    // British alone has the user's tomato; the user's word wins over a
    // function word in every accent
    assert_eq!(read(Accent::Gb, Some(&lexicon)), "ˈðiː ˈtəʊ.meɪ.tə");
    assert_eq!(read(Accent::Au, Some(&lexicon)), "ˈðiː tə.ˈmɐː.ˌɾəʉ");
    assert_eq!(read(Accent::Gb, None), "ðə tə.ˈmɑː.ˌtəʊ");

    // Through the front door, as the engine does it
    let mut british = Frontend::new(GB);
    let plain = british.process(&chars("tomato"), Punctuation::Period, false);
    british.set_user_lexicon(Some(lexicon));
    assert_ne!(british.process(&chars("tomato"), Punctuation::Period, false), plain);
}

#[test]
fn a_number_is_said_as_the_accent_says_it() {
    same(&[("21", "twenty-one"), ("1st", "first")]);
    assert_eq!(said("105", US), said("one hundred five", US));
    assert_eq!(said("105", GB), said("one hundred and five", GB));
    assert_eq!(said("105", AU), said("one hundred and five", AU));
}

#[test]
fn every_entry_of_the_lexicon_can_be_said_in_every_accent() {
    use super::{dia, function, lexicon, mapping};
    let mut words = 0;
    let mut before = String::new();
    for (word, entry) in lexicon::entries() {
        words += 1;
        assert!(before < word, "{before} before {word}: the table is sorted");
        assert_eq!(lexicon::lookup(&word), Some(entry), "{word}");
        for accent in Accent::ALL {
            let forms: Vec<_> = entry.forms(accent).collect();
            assert!(!forms.is_empty(), "{word} has no form for {accent:?}");
            for (form, uses) in forms {
                assert!(uses.bytes().all(|tag| b"nvjpm".contains(&tag)), "{word}: {uses}");
                let said = mapping::sounds(&dia::parse(form), accent);
                assert!(said.sounds.iter().all(|sound| sound.ph as usize >= Ph::EnKit as usize), "{word}: {form}");
                if !form.bytes().any(dia::is_vowel) {
                    // hm, sh, 's: nothing to stress
                    assert!(form.bytes().all(dia::is_consonant), "{word}: {form}");
                    continue;
                }
                assert!(dia::is_form(form), "{word}: {form}");
                assert!(said.sounds.iter().any(|sound| sound.is_nucleus()), "{word}: {form} in {accent:?}");
                // A main stress, but for the words with a weak form, which
                // the table of function words reads, and the clipped ones
                // ('em, 'cause)
                let stressed = form.bytes().any(|c| c == dia::PRIMARY);
                assert!(stressed || function::find(&word).is_some() || word.starts_with('\''), "{word}: {form}");
            }
        }
        before = word;
    }
    assert_eq!(words, lexicon::len());
    assert!(words > 100_000);
}

#[test]
fn how_a_word_is_known_is_told_apart() {
    use super::standing_of;
    for (word, standing) in [
        ("the", "function"),
        ("water", "verified"),
        ("tables", "confirmed"),
        ("waterfall", "single"),
        ("touchscreen", "compound"),
        ("blorfing", "rules"),
        ("nvda", "spelled"),
    ] {
        assert_eq!(standing_of(word, US), Some(standing), "{word}");
    }
    // No dictionary of Australian English was read: its forms come from the
    // others by rule, and have a source where Wiktionary labels the same
    // form Australian (one source), or where a second one was read by hand
    assert_eq!(standing_of("tables", AU), Some("derived"));
    assert_eq!(standing_of("water", AU), Some("single"));
    assert_eq!(standing_of("can't", AU), Some("verified"));
    assert_eq!(standing_of("water", Language::Croatian), None);
}

/// What the melody is made from, for each clause of a text: the kind of the
/// clause, its tune and the word (counted among the words said) that carries
/// the main accent, with how much it stands out.
fn melody_of(text: &str, language: Language) -> Vec<(ClauseKind, u8, u16, u8)> {
    let accent = Accent::of(language).expect("an English locale");
    let rules = crate::languages::rules(language);
    let chars = chars(text);
    let mut clauses = crate::text::clauses::split_clauses(&chars);
    rules.mark_clauses(&mut clauses);
    clauses
        .iter()
        .map(|clause| {
            let utterance = frontend::process(&clause.text, clause.punct, accent, false, None);
            let top = utterance.phones.iter().max_by_key(|phone| phone.prominence).expect("a clause with sounds");
            (utterance.kind, utterance.tune, top.word, top.prominence)
        })
        .collect()
}

const FOCUS: char = crate::text::marks::FOCUS_MARK;

#[test]
fn punctuation_and_word_order_choose_the_tune() {
    use frontend::tune;
    for language in Language::ENGLISH {
        let one = |text: &str| {
            let clauses = melody_of(text, language);
            assert_eq!(clauses.len(), 1, "{text}");
            (clauses[0].0, clauses[0].1)
        };
        let code = language.code();
        // The same words, three sentences
        assert_eq!(one("You finished the report."), (ClauseKind::Statement, tune::PLAIN), "{code}");
        assert_eq!(one("You finished the report?"), (ClauseKind::YesNoQuestion, tune::DECLARATIVE_QUESTION), "{code}");
        assert_eq!(one("You finished the report!"), (ClauseKind::Exclamation, tune::PLAIN), "{code}");
        // A question word, and the order of a question
        assert_eq!(one("When did you finish the report?"), (ClauseKind::WhQuestion, tune::PLAIN), "{code}");
        assert_eq!(one("Did you finish the report?"), (ClauseKind::YesNoQuestion, tune::PLAIN), "{code}");
        // A question inside a statement is no question
        assert_eq!(one("I asked when you finished the report."), (ClauseKind::Statement, tune::PLAIN), "{code}");
        assert_eq!(
            one("She wondered whether you finished the report."),
            (ClauseKind::Statement, tune::PLAIN),
            "{code}"
        );

        // The items of a list, and the sentence's own end after them
        let list: Vec<u8> = melody_of("We bought apples, pears, and plums.", language).iter().map(|c| c.1).collect();
        assert_eq!(list, [tune::LIST_ITEM, tune::LIST_ITEM, tune::PLAIN], "{code}");
        // A name called after a sentence; the sentence keeps its own tune
        let called = melody_of("Where are you going, Willy?", language);
        assert_eq!((called[0].0, called[1].1), (ClauseKind::WhQuestion, tune::VOCATIVE), "{code}");
        // A tag after a statement, which falls before it
        let tag = melody_of("It is late, isn't it?", language);
        assert_eq!((tag[0].1, tag[1].1), (tune::FALL, tune::TAG), "{code}");
    }
}

#[test]
fn the_australian_rise_is_for_a_statement_that_goes_on_and_never_for_its_end() {
    use frontend::tune;
    let rising = |text: &str, language: Language| -> Vec<bool> {
        melody_of(text, language).iter().map(|clause| clause.1 == tune::HIGH_RISE).collect()
    };
    let story = "We walked to the old station, and then the train arrived.";
    // A clause of some length before a joining word, never the last
    assert_eq!(rising(story, AU), [true, false]);
    // American and British have no such tune
    assert!(rising(story, US).iter().all(|&rise| !rise));
    assert!(rising(story, GB).iter().all(|&rise| !rise));
    // Not on a sentence of one clause, a short item of a list, a question or
    // an exclamation
    for text in [
        "You finished the report.",
        "The report is finished.",
        "We bought apples, pears, and plums.",
        "She went to the shop, bought some milk, and then she walked home.",
        "We walked to the old station, and then did the train arrive?",
        "It was late, and we left.",
        "Did you finish the report?",
        "You finished the report!",
        "Yes, I did.",
    ] {
        assert!(rising(text, AU).iter().all(|&rise| !rise), "{text}");
    }
}

#[test]
fn the_main_accent_is_on_the_last_word_with_content_or_on_the_marked_one() {
    use frontend::prominence;
    for language in Language::ENGLISH {
        let nucleus = |text: &str| {
            let clauses = melody_of(text, language);
            (clauses[0].2, clauses[0].3)
        };
        let code = language.code();
        // you finished the REPORT
        assert_eq!(nucleus("You finished the report."), (3, prominence::NUCLEUS), "{code}");
        // "one" stands for a noun said before and takes no accent
        assert_eq!(nucleus("I asked for the red one."), (4, prominence::NUCLEUS), "{code}");
        // A function word at the end does not take it either
        assert_eq!(nucleus("I gave the report to him."), (3, prominence::NUCLEUS), "{code}");
        // The mark moves it, and the word stands out more
        assert_eq!(nucleus(&format!("I {FOCUS}asked for the red one.")), (1, prominence::FOCUS), "{code}");
        assert_eq!(nucleus(&format!("I asked for the {FOCUS}red one.")), (4, prominence::FOCUS), "{code}");
        assert_eq!(nucleus(&format!("{FOCUS}You finished the report.")), (0, prominence::FOCUS), "{code}");
        // Of a marked stretch, its last word with content
        assert_eq!(
            nucleus(&format!("I asked for {FOCUS}the {FOCUS}red {FOCUS}car today.")),
            (5, prominence::FOCUS),
            "{code}"
        );
        // Capital letters are no mark: the words are the same, and so is
        // the accent
        assert_eq!(nucleus("I ASKED for the red one."), nucleus("I asked for the red one."), "{code}");
        assert_eq!(said("I ASKED for the red one.", language), said("I asked for the red one.", language), "{code}");
        // The mark changes no sound
        assert_eq!(
            said(&format!("I {FOCUS}asked for the red one."), language),
            said("I asked for the red one.", language),
            "{code}"
        );
    }
}

#[test]
fn a_host_marks_the_words_it_was_told_to_emphasize() {
    use crate::text::marks::mark_focus;
    assert_eq!(mark_focus("red"), format!("{FOCUS}red"));
    assert_eq!(mark_focus(" red car "), format!(" {FOCUS}red {FOCUS}car "));
    assert_eq!(mark_focus("\"red\", 2 of them"), format!("\"red\", {FOCUS}2 {FOCUS}of {FOCUS}them"));
    assert_eq!(mark_focus(""), "");
    assert_eq!(mark_focus(" - "), " - ");
}

/// The verification tables (`tools/english/verification/en_us.tsv`, `en_gb.tsv`,
/// `en_au.tsv`, written by `tools/english/verify.py`) lay what the engine says
/// beside its sources. Every row's `actual` must be what the engine says now:
/// a verified row is a pronunciation two written sources agree with, and a
/// change that moves one fails here; a change that moves another row asks
/// for the tables to be made again, and its status to be looked at.
#[test]
fn the_verification_tables_are_what_the_engine_says() {
    let tables = [
        (US, "en-US", include_str!("../../../../tools/english/verification/en_us.tsv")),
        (GB, "en-GB", include_str!("../../../../tools/english/verification/en_gb.tsv")),
        (AU, "en-AU", include_str!("../../../../tools/english/verification/en_au.tsv")),
    ];
    let words = |text: &str| -> Vec<String> {
        text.split_whitespace()
            .map(|piece| piece.trim_matches(|c: char| !c.is_alphanumeric() && c != '\'').to_lowercase())
            .collect()
    };
    let mut wrong = Vec::new();
    for (language, code, table) in tables {
        let mut rows = 0;
        let mut verified = 0;
        for line in table.lines().filter(|line| !line.starts_with('#') && !line.is_empty()) {
            let fields: Vec<&str> = line.split('\t').collect();
            assert_eq!(fields.len(), 9, "{code}: {line}");
            let (word, context, actual, status) = (fields[0], fields[1], fields[3], fields[8]);
            assert!(matches!(status, "verified" | "single" | "unresolved" | "predicted"), "{code}: {line}");
            rows += 1;
            verified += usize::from(status == "verified");
            let text = if context == "-" { word } else { context };
            let said = super::phones_of(text, language).unwrap_or_default();
            let found = if context == "-" {
                said.clone()
            } else {
                // The word's part of the sentence
                let tokens: Vec<&str> =
                    said.split_whitespace().filter(|token| !matches!(*token, "|" | "\u{2016}")).collect();
                let (all, target) = (words(context), words(word));
                (0..all.len())
                    .find(|&at| all[at..].starts_with(&target))
                    .filter(|_| tokens.len() == all.len())
                    .map(|at| tokens[at..at + target.len()].join(" "))
                    .unwrap_or_default()
            };
            if found != actual {
                wrong.push(format!(
                    "{code} {status}: {word} ({context}): the table has {actual}, the engine says {found}"
                ));
            }
        }
        // The tables are whole: the words the request named, the described
        // ones and the two thousand frequent ones
        assert!(rows > 2000, "{code}: {rows} rows");
        if language != AU {
            assert!(verified > 1500, "{code}: {verified} verified rows");
        }
    }
    assert!(wrong.is_empty(), "{} rows, the first: {:#?}", wrong.len(), &wrong[..wrong.len().min(8)]);
}

// ---------------------------------------------------------------------------
// The sounds: what the realization hands the builder for a word. The numbers
// are those of `realization.rs`, `phones.rs` and `acoustics.rs`, where their
// sources are named; these tests check that a word gets them. They say
// nothing of how it sounds.
// ---------------------------------------------------------------------------

/// The sounds of every phone of a text at a rate.
fn sounds(text: &str, accent: Accent, speed: f32) -> Vec<Vec<Sound>> {
    let own = match accent {
        Accent::Us => &realization::US,
        Accent::Gb => &realization::GB,
        Accent::Au => &realization::AU,
    };
    let utt = frontend::process(&chars(text), Punctuation::Period, accent, false, None);
    let ms = own.durations(&utt, speed);
    (0..utt.phones.len())
        .map(|i| {
            let mut out = Vec::new();
            own.segments(&utt, i, ms[i], speed, &mut out);
            assert!(out.iter().all(|sound| sound.ms > 0.0), "{text}: a sound of no time in {:?}", utt.phones[i].ph);
            out
        })
        .collect()
}

fn time(sounds: &[Sound]) -> f32 {
    sounds.iter().map(|sound| sound.ms).sum()
}

/// The time from the release of the stop that begins a text to the voice.
fn voice_onset_of(text: &str, accent: Accent, speed: f32) -> f32 {
    let all = sounds(text, accent, speed);
    let stop = all.iter().find(|phone| phone[0].part == Part::Closure).expect("a stop");
    stop.iter().filter(|sound| sound.part != Part::Closure).map(|sound| sound.ms).sum()
}

#[test]
fn p_t_and_k_have_their_breath_and_lose_it_after_s() {
    let near = |text: &str, accent: Accent, ms: f32| {
        let has = voice_onset_of(text, accent, 1.0);
        assert!((has - ms).abs() < 1.0, "{text}: {has:.1} ms to the voice, not {ms:.1}");
    };
    // Before a stressed vowel (LA67; MI19 scaled)
    near("pie", Accent::Us, 35.0);
    near("tie", Accent::Us, 48.0);
    near("key", Accent::Us, 55.0);
    near("tie", Accent::Au, 54.0);
    near("buy", Accent::Us, 10.0);
    near("guy", Accent::Us, 20.0);
    // After s, and before r, l and w (K73b Table VII-1)
    near("spy", Accent::Us, 35.0 * 11.0 / 47.0);
    near("sky", Accent::Us, 55.0 * 30.0 / 70.0);
    near("try", Accent::Us, 48.0 * 93.0 / 64.0);
    near("play", Accent::Us, 35.0 * 61.0 / 47.0);
    near("queen", Accent::Us, 55.0 * 93.0 / 70.0);
    near("dry", Accent::Us, 10.0 * 23.0 / 14.0);
    // The r after t keeps a little of its voice (K73a Table XIX-3)
    let tree = sounds("tree", Accent::Us, 1.0);
    assert!((time(&tree[1]) - 27.0).abs() < 1.0, "the r of tree: {:.1} ms", time(&tree[1]));
    // The breath of a faster voice shortens by the root of the rate
    let fast = voice_onset_of("tie", Accent::Us, 3.0);
    assert!((fast - 48.0 / 3.0f32.sqrt()).abs() < 1.0, "tie at three times the rate: {fast:.1} ms");
}

#[test]
fn a_vowel_is_shorter_before_p_t_k_than_before_b_d_g() {
    for accent in [Accent::Us, Accent::Gb, Accent::Au] {
        for (short, long) in [("seat", "seed"), ("back", "bag"), ("rope", "robe")] {
            let vowel = |text: &str| time(&sounds(text, accent, 1.0)[1]);
            let (short_ms, long_ms) = (vowel(short), vowel(long));
            assert!(short_ms < 0.8 * long_ms, "{accent:?}: {short} {short_ms:.0} ms, {long} {long_ms:.0} ms");
        }
    }
}

#[test]
fn m_n_and_ng_differ_in_the_antiresonance_of_their_murmur() {
    for accent in [Accent::Us, Accent::Gb, Accent::Au] {
        let zero = |text: &str| sounds(text, accent, 1.0).last().expect("phones")[0].zero.map(|zero| zero[0]);
        assert_eq!(zero("sum"), Some(1000.0), "{accent:?}");
        assert_eq!(zero("sun"), Some(1700.0), "{accent:?}");
        assert_eq!(zero("sung"), None, "{accent:?}");
    }
}

#[test]
fn the_burst_of_k_and_g_follows_the_vowel() {
    let burst = |text: &str| {
        let all = sounds(text, Accent::Us, 1.0);
        let release = all[0].iter().find(|sound| sound.part == Part::Release).copied().expect("a release");
        release.spectrum
    };
    // Before a front vowel the row's burst, before the others the one at
    // the second formant (K80 p. 987; Z76 p. 119)
    assert_eq!(burst("key"), None);
    assert_eq!(burst("gate"), None);
    assert_eq!(burst("call"), Some(phones::VELAR_BACK_BURST));
    assert_eq!(burst("goose"), Some(phones::VELAR_BACK_BURST));
    assert_eq!(burst("tea"), None);
    // ... and before a syllabic dark l (Michael, pickle) the velar keeps its
    // compact back burst so /k/ is never blurred toward /p/
    let michael = sounds("Michael", Accent::Us, 1.0);
    let k_release = michael[2].iter().find(|sound| sound.part == Part::Release).copied().expect("k release");
    assert_eq!(k_release.spectrum, Some(phones::VELAR_BACK_BURST));
    // ... and so does where the second formant sets out (F94)
    assert!(phones::velar_onset(997.0) < 1400.0 && phones::velar_onset(2322.0) > 2250.0);
}

#[test]
fn compounds_loanwords_and_common_terms_are_pronounced_cleanly() {
    check(&[
        ("Wi-Fi", "ˈwaɪ.ˌfaɪ", "ˈwaɪ.ˌfaɪ", "ˈwɑe.ˌfɑe"),
        // iOS/macOS UI uses U+2011 non-breaking hyphen, and VoiceOver strips
        // hyphens to spaces at Default/None punctuation ("Wi Fi")
        ("Wi\u{2011}Fi", "ˈwaɪ.ˌfaɪ", "ˈwaɪ.ˌfaɪ", "ˈwɑe.ˌfɑe"),
        ("Wi Fi", "ˈwaɪ.ˌfaɪ", "ˈwaɪ.ˌfaɪ", "ˈwɑe.ˌfɑe"),
        ("Wi-Fi's", "ˈwaɪ.ˌfaɪz", "ˈwaɪ.ˌfaɪz", "ˈwɑe.ˌfɑez"),
        ("WiFi", "ˈwaɪ.ˌfaɪ", "ˈwaɪ.ˌfaɪ", "ˈwɑe.ˌfɑe"),
        ("Sunday", "ˈsʌn.ˌdeɪ", "ˈsʌn.ˌdeɪ", "ˈsɐn.ˌdæɪ"),
        ("Friday", "ˈfɹaɪ.ˌdeɪ", "ˈfɹaɪ.ˌdeɪ", "ˈfɹɑe.ˌdæɪ"),
        ("How are you?", "ˈhaʊ ˈɑɹ ju", "ˈhaʊ ˈɑː juː", "ˈhæɔ ˈɐː jʉː"),
        ("Are you ready?", "ˈɑɹ ju ˈɹɛ.ɾi", "ˈɑː juː ˈɹɛ.di", "ˈɐː jʉː ˈɹe.ɾi"),
        ("café", "kə.ˈfeɪ", "ˈka.feɪ", "ˈkæ.fæɪ"),
        ("résumé", "ˈɹɛ.zə.ˌmeɪ", "ˈɹɛ.zə.ˌmeɪ", "ˈɹe.zə.ˌmæɪ"),
        ("Ms. Lee", "ˈmɪz ˈli", "ˈmɪz ˈliː", "ˈmɪz ˈliː"),
        ("sign-in", "ˈsaɪn ˈɪn", "ˈsaɪn ˈɪn", "ˈsɑen ˈɪn"),
        ("85%", "ˈeɪ.ɾi ˈfaɪv pɚ.ˈsɛnt", "ˈeɪ.ti ˈfaɪv pə.ˈsɛnt", "ˈæɪ.ɾi ˈfɑev pə.ˈsent"),
        ("W", "ˈdʌ.bl̩.ˌju", "ˈdʌ.bl̩.ˌjuː", "ˈdɐ.bl̩.ˌjʉː"),
        ("re-enter", "ˈɹi ˈɛn.tɚ", "ˈɹiː ˈɛn.tə", "ˈɹiː ˈen.tə"),
        ("PostgreSQL", "ˈpoʊst.ˌɡɹɛ.ˌskju.ˈɛl", "ˈpəʊst.ˌɡɹɛ.ˌskjuː.ˈɛl", "ˈpəʉst.ˌɡɹe.ˌskjʉː.ˈel"),
        // Interconsonantal r is never dropped in non-rhotic accents
        ("Laprdus", "ˈlæ.pɹə.ɾəs", "ˈla.pɹə.dəs", "ˈlæ.pɹə.ɾəs"),
    ]);
    // Non-geminate stop clusters keep an audible release burst, /dʒ/ keeps
    // strong palatal frication, and syllabic /l̩/ in Michael keeps a full
    // two-part vocalic-onset + dark-lateral realization
    for accent in [Accent::Us, Accent::Gb, Accent::Au] {
        let fact = sounds("fact", accent, 1.0);
        assert!(fact[2].iter().any(|s| s.part == Part::Release && s.burst > 0.0), "{accent:?}: k in fact");
        let image = sounds("image", accent, 1.0);
        let jh_rel = image[3].iter().find(|s| s.part == Part::Release).expect("jh release");
        assert!(jh_rel.ms >= 40.0 && jh_rel.burst >= 0.5, "{accent:?}: dʒ in image ({:.1} ms)", jh_rel.ms);
        let michael = sounds("Michael", accent, 1.0);
        assert!(michael[3].len() == 2 && time(&michael[3]) >= 90.0, "{accent:?}: syllabic l in Michael");
    }
}

#[test]
fn a_diphthong_glides_between_two_steady_ends() {
    for accent in [Accent::Us, Accent::Gb, Accent::Au] {
        for text in ["time", "town", "boys", "make", "home"] {
            let vowel = &sounds(text, accent, 1.0)[1];
            assert!(vowel.len() >= 3, "{accent:?} {text}: {} parts", vowel.len());
            assert!(vowel[0].has_target && !vowel[1].has_target && !vowel[2].has_target, "{accent:?} {text}");
            // The glide has two fifths of the longest vowel there is, the
            // one of "boys" alone, and most of FACE and GOAT
            let glide = vowel[1].ms + vowel[2].ms;
            let least = if matches!(text, "make" | "home") { 0.6 } else { 0.4 };
            assert!(glide > least * time(vowel), "{accent:?} {text}: the glide is {glide:.0} of {:.0} ms", time(vowel));
            assert_ne!(vowel[1].f, vowel[2].f, "{accent:?} {text}");
        }
    }
    // PRICE and CHOICE begin with a steady stretch, FACE and GOAT all but
    // without one (G68 Table I)
    let start = |text: &str| {
        let vowel = &sounds(text, Accent::Us, 1.0)[1];
        vowel[0].ms / time(vowel)
    };
    assert!(start("time") > 0.2 && start("boys") > 0.25, "{:.2} {:.2}", start("time"), start("boys"));
    assert!(start("make") < 0.16 && start("home") < 0.16, "{:.2} {:.2}", start("make"), start("home"));
    // Before a pause the vowel fades from its middle on, as one sound would
    let last = &sounds("my", Accent::Us, 1.0)[1];
    assert!(last[0].av > last[last.len() - 1].av, "my: {:?}", last.iter().map(|sound| sound.av).collect::<Vec<_>>());
}

#[test]
fn every_sound_keeps_some_time_at_the_fastest_rates() {
    for accent in [Accent::Us, Accent::Gb, Accent::Au] {
        for speed in [2.0f32, 3.0, 4.0] {
            for text in ["The quick brown fox jumps over the lazy dog.", "Strengths and sixths, twelfths, rhythms."] {
                for phone in sounds(text, accent, speed) {
                    let ms = time(&phone);
                    assert!(ms >= 4.0, "{accent:?} x{speed} {text}: {:?} has {ms:.1} ms", phone[0].ph);
                }
            }
        }
    }
}
