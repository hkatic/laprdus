//! The SAPI5 voice tokens: one for every voice in every language it speaks
//! (the maintainer's request of 2026-12-01), named "Laprdus <name> -
//! <language>": "Laprdus Krešimir - Croatian", "Laprdus Boštjan - Slovenian",
//! "Laprdus Đedo - Serbian", "Laprdus Janusz - Polish". 17 in Croatian,
//! Serbian and Bosnian, 13 in Slovenian and in Polish (the recorded voices
//! do not speak them), and three in Spanish and in each of the three English
//! accents: "Laprdus Michael - English (United Kingdom)".
//!
//! The registration of the library writes them (`DllRegisterServer`, which
//! the installer calls for both libraries: each writes the registry view of
//! its own architecture), so a new voice, name or language needs no change of
//! the installer. A token's key is plain ASCII and stays the same as long as
//! the order of the voices and the numbers of the languages
//! ([`token_number()`]) do:
//! `Laprdus_<language number><rank>_<code>_<id>`, the default voice ranked 0
//! and so listed first in its language (`Laprdus_100_hr_zvonko`,
//! `Laprdus_106_hr_stojan`, `Laprdus_400_sl_zvonko`,
//! `Laprdus_500_pl_zvonko`). Applications and screen readers save the key:
//! do not change the scheme. (The ranks after Josip moved up by one when
//! Vlado was removed on 2026-12-01, before any release had them.)

use laprdus::language::Language;
use laprdus::voice::{self, DEFAULT_VOICE_ID, VOICES, Voice};
use windows_registry::Key;

/// Where SAPI looks for voices, under `HKEY_LOCAL_MACHINE`.
pub const TOKENS_KEY: &str = r"SOFTWARE\Microsoft\Speech\Voices\Tokens";

/// One voice token: a voice in a language it speaks.
#[derive(Debug, PartialEq)]
pub struct Token {
    /// The token's key under [`TOKENS_KEY`].
    pub key: String,
    /// What SAPI shows: "Laprdus Krešimir - Croatian".
    pub name: String,
    pub voice: &'static Voice,
    pub language: Language,
}

impl Token {
    /// The default voice, marked as the vendor's preferred one so that SAPI
    /// picks it for a language when it chooses among the Laprdus tokens.
    /// Not in English: Windows has English voices of its own, and a Laprdus
    /// voice does not put itself before them where a program asks SAPI for
    /// "an English voice".
    pub fn preferred(&self) -> bool {
        self.voice.id == DEFAULT_VOICE_ID && !self.language.is_english()
    }
}

/// The number of a language in the keys of its tokens. It is fixed, not the
/// language's place in [`Language::ALL`], so that languages may ship in any
/// order without moving the keys that hosts have saved. A number is never
/// given to another language.
fn token_number(language: Language) -> u32 {
    match language {
        Language::Croatian => 1,
        Language::Serbian => 2,
        Language::Bosnian => 3,
        Language::Slovenian => 4,
        Language::Polish => 5,
        Language::Spanish => 6,
        Language::EnglishUs => 7,
        Language::EnglishGb => 8,
        Language::EnglishAu => 9,
    }
}

/// Every token, by language and then with the default voice first and the
/// others in the order of the registry.
pub fn tokens() -> Vec<Token> {
    let mut tokens = Vec::new();
    for language in Language::ALL {
        for (index, voice) in VOICES.iter().copied().enumerate() {
            let Some(name) = voice.name_in(language) else { continue };
            let rank = if voice.id == DEFAULT_VOICE_ID { 0 } else { index + 1 };
            tokens.push(Token {
                key: format!("Laprdus_{}{rank:02}_{}_{}", token_number(language), language.short_code(), voice.id),
                name: format!("Laprdus {name} - {}", language.english_name()),
                voice,
                language,
            });
        }
    }
    tokens.sort_by(|a, b| a.key.cmp(&b.key));
    tokens
}

/// Every identifier of the language, in hexadecimal: SAPI gives a stretch of
/// text marked with a language to a voice whose token names that identifier,
/// and leaves it with the voice in use, in that voice's language, where none
/// does (ISSUES.md I-132: sr-Latn-RS is 241A, and the tokens named 81A alone).
/// A host that wants one identifier takes the first.
fn language_attribute(language: Language) -> String {
    language.lcids().iter().map(|lcid| format!("{lcid:X}")).collect::<Vec<_>>().join(";")
}

/// Writes every token under `tokens_key` for the class `clsid` ("{...}"),
/// after removing every other token of that class: those of earlier versions
/// (one per language, "LaprdusCroatian"; one per voice before that) and any
/// left over.
pub fn register(tokens_key: &Key, clsid: &str) -> windows_registry::Result<()> {
    let current = tokens();
    remove(tokens_key, clsid, |key| current.iter().any(|token| token.key == key))?;
    for token in &current {
        let key = tokens_key.create(&token.key)?;
        key.set_string("", &token.name)?;
        key.set_string("CLSID", clsid)?;
        key.set_string("VoiceId", token.voice.id)?;
        key.set_string("Language", token.language.short_code())?;
        let attributes = key.create("Attributes")?;
        attributes.set_string("Name", &token.name)?;
        attributes.set_string("Language", language_attribute(token.language))?;
        attributes.set_string("Gender", token.voice.gender.as_str())?;
        attributes.set_string("Age", token.voice.age.as_str())?;
        attributes.set_string("Vendor", "Laprdus")?;
        if token.preferred() {
            attributes.set_string("VendorPreferred", "")?;
        } else {
            let _ = attributes.remove_value("VendorPreferred");
        }
    }
    Ok(())
}

/// Removes every token of the class `clsid` under `tokens_key` that `keep`
/// does not keep.
pub fn remove(tokens_key: &Key, clsid: &str, keep: impl Fn(&str) -> bool) -> windows_registry::Result<()> {
    let ours: Vec<String> = tokens_key
        .keys()?
        .filter(|key| !keep(key))
        .filter(|key| {
            tokens_key
                .open(key)
                .and_then(|token| token.get_string("CLSID"))
                .is_ok_and(|class| class.eq_ignore_ascii_case(clsid))
        })
        .collect();
    for key in ours {
        tokens_key.remove_tree(key)?;
    }
    Ok(())
}

/// The token keys of earlier versions and the token of this version a user's
/// choice of them moves to: the same voice (an old id is the voice it became,
/// as in `voice::ALIASES`) in the language it spoke then. The installer moves
/// Windows' default voice by this table (`MoveDefaultVoice` in
/// `installers/windows/laprdus_sapi5.iss`), the NVDA add-on the voice of
/// NVDA's SAPI5 synthesizers (`_OLD_SAPI5_TOKENS` in its `installTasks.py`);
/// the tests below check that both carry exactly these pairs and that every
/// target is a token. Until 2026-12-02 only the four language tokens were
/// moved, and a voice chosen in 1.0 fell back to another voice of Windows,
/// possibly an English one (I-12).
///
/// - 1.0 (and until 2026-10-16): one token per voice, its native language
///   (Vlado and Đedo were Serbian; Đedo's key was `LaprdusDjed` after
///   2026-02-08, `LaprdusDjedo` in 1.0).
/// - 2026-10-16 to 2026-12-01: one token per language, which spoke the voice
///   of `settings.json`: the default voice now (Polish in the first Polish
///   test builds).
pub const OLD_TOKENS: [(&str, &str); 24] = [
    ("LaprdusJosip", "Laprdus_101_hr_josip"),
    ("LaprdusVlado", "Laprdus_201_sr_josip"),
    ("LaprdusDetence", "Laprdus_102_hr_detence"),
    ("LaprdusBaba", "Laprdus_103_hr_baba"),
    ("LaprdusDjedo", "Laprdus_204_sr_djedo"),
    ("LaprdusDjed", "Laprdus_204_sr_djedo"),
    ("LaprdusZvonko", "Laprdus_100_hr_zvonko"),
    ("LaprdusStojan", "Laprdus_206_sr_stojan"),
    ("LaprdusMirsad", "Laprdus_307_bs_mirsad"),
    ("LaprdusOrguljas", "Laprdus_108_hr_orguljas"),
    ("LaprdusKlapa", "Laprdus_109_hr_dalmacija_klapa"),
    ("LaprdusTrubac", "Laprdus_210_sr_trubac"),
    ("LaprdusHarmonikas", "Laprdus_211_sr_harmonikas"),
    ("LaprdusSevdalija", "Laprdus_312_bs_sevdalija"),
    ("LaprdusSazlija", "Laprdus_313_bs_sazlija"),
    ("LaprdusPjevac", "Laprdus_114_hr_lika_velebit"),
    ("LaprdusPevac", "Laprdus_215_sr_solunac"),
    ("LaprdusSolist", "Laprdus_316_bs_sarajevo_bembasa"),
    ("LaprdusBecarac", "Laprdus_117_hr_becarac"),
    ("LaprdusCroatian", "Laprdus_100_hr_zvonko"),
    ("LaprdusSerbian", "Laprdus_200_sr_zvonko"),
    ("LaprdusBosnian", "Laprdus_300_bs_zvonko"),
    ("LaprdusSlovenian", "Laprdus_400_sl_zvonko"),
    ("LaprdusPolish", "Laprdus_500_pl_zvonko"),
];

/// The voice of a token that names none: the default voice.
pub fn voice_of(voice_id: Option<&str>) -> &'static Voice {
    voice_id.and_then(voice::find).unwrap_or_else(voice::default_voice)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn one_token_for_every_voice_in_every_language_it_speaks() {
        let tokens = tokens();
        assert_eq!(tokens.len(), 89);
        let count = |language| tokens.iter().filter(|token| token.language == language).count();
        assert_eq!(Language::ALL.map(count), [17, 17, 17, 13, 13, 3, 3, 3, 3]);
        let token = |key: &str| tokens.iter().find(|token| token.key == key).unwrap_or_else(|| panic!("{key}"));
        assert_eq!(token("Laprdus_100_hr_zvonko").name, "Laprdus Zvonko - Croatian");
        assert_eq!(token("Laprdus_106_hr_stojan").name, "Laprdus Krešimir - Croatian");
        assert_eq!(token("Laprdus_400_sl_zvonko").name, "Laprdus Boštjan - Slovenian");
        assert_eq!(token("Laprdus_600_es_zvonko").name, "Laprdus Mateo - Spanish");
        assert_eq!(token("Laprdus_606_es_stojan").name, "Laprdus Gabriel - Spanish");
        assert_eq!(token("Laprdus_607_es_mirsad").name, "Laprdus Rafael - Spanish");
        assert_eq!(token("Laprdus_204_sr_djedo").name, "Laprdus Đedo - Serbian");
        assert_eq!(token("Laprdus_409_sl_dalmacija_klapa").name, "Laprdus Dalmacija Klapa - Slovenian");
        assert_eq!(token("Laprdus_500_pl_zvonko").name, "Laprdus Janusz - Polish");
        assert_eq!(token("Laprdus_506_pl_stojan").name, "Laprdus Franciszek - Polish");
        assert_eq!(token("Laprdus_507_pl_mirsad").name, "Laprdus Piotr - Polish");
        assert!(!tokens.iter().any(|token| token.language == Language::Slovenian && !token.voice.is_formant()));
        assert!(!tokens.iter().any(|token| token.language == Language::Polish && !token.voice.is_formant()));
        // English: Michael, John and Chris in each accent, and nobody else
        assert_eq!(token("Laprdus_700_en_us_zvonko").name, "Laprdus Michael - English (United States)");
        assert_eq!(token("Laprdus_706_en_us_stojan").name, "Laprdus John - English (United States)");
        assert_eq!(token("Laprdus_707_en_us_mirsad").name, "Laprdus Chris - English (United States)");
        assert_eq!(token("Laprdus_800_en_gb_zvonko").name, "Laprdus Michael - English (United Kingdom)");
        assert_eq!(token("Laprdus_806_en_gb_stojan").name, "Laprdus John - English (United Kingdom)");
        assert_eq!(token("Laprdus_907_en_au_mirsad").name, "Laprdus Chris - English (Australia)");
        // Each language begins with the default voice, which is the vendor's
        // preferred one but in English; keys and names are unique
        for language in Language::ALL {
            let first = tokens.iter().find(|token| token.language == language).unwrap();
            assert_eq!(first.voice.id, DEFAULT_VOICE_ID, "{language:?}");
            assert_eq!(first.preferred(), !language.is_english(), "{language:?}");
        }
        // The language a token names is the language the driver speaks
        for token in &tokens {
            assert_eq!(Language::parse(token.language.short_code()), Some(token.language), "{}", token.key);
        }
        let mut keys: Vec<&str> = tokens.iter().map(|token| token.key.as_str()).collect();
        let mut names: Vec<&str> = tokens.iter().map(|token| token.name.as_str()).collect();
        keys.dedup();
        names.sort();
        names.dedup();
        assert_eq!((keys.len(), names.len()), (89, 89));
        assert!(keys.iter().all(|key| key.is_ascii() && !key.contains(['\\', ' '])));
    }

    /// Hosts save the keys: a language keeps its number whatever languages
    /// come before it in the list.
    #[test]
    fn every_language_keeps_its_token_number() {
        let numbers = Language::ALL.map(|language| (language.short_code(), token_number(language)));
        assert_eq!(
            numbers,
            [
                ("hr", 1),
                ("sr", 2),
                ("bs", 3),
                ("sl", 4),
                ("pl", 5),
                ("es", 6),
                ("en_us", 7),
                ("en_gb", 8),
                ("en_au", 9)
            ]
        );
    }

    #[test]
    fn registration_writes_the_tokens_and_removes_the_old_ones() {
        const CLSID: &str = "{D4B5A4E1-8B5C-4C5D-9E6F-1A2B3C4D5E6F}";
        let root = format!(r"Software\LaprdusTokensTest{}", std::process::id());
        let tokens_key = windows_registry::CURRENT_USER.create(&root).expect("a test key");
        // A token of the last version, one of another vendor
        tokens_key.create("LaprdusCroatian").and_then(|key| key.set_string("CLSID", CLSID)).unwrap();
        tokens_key
            .create("Other")
            .and_then(|key| key.set_string("CLSID", "{00000000-0000-0000-0000-000000000001}"))
            .unwrap();

        register(&tokens_key, CLSID).expect("registered");
        let keys: Vec<String> = tokens_key.keys().unwrap().collect();
        // Ours, 89, and the other vendor's
        assert_eq!(keys.len(), 90, "{keys:?}");
        assert!(keys.contains(&"Other".to_owned()) && !keys.contains(&"LaprdusCroatian".to_owned()));
        let baba = tokens_key.open(r"Laprdus_303_bs_baba\Attributes").unwrap();
        assert_eq!(baba.get_string("Name").unwrap(), "Laprdus Baba - Bosnian");
        assert_eq!(baba.get_string("Language").unwrap(), "141A;201A;641A;681A;781A");
        // sr-Latn-RS and sr-Cyrl-RS, today's Serbian (ISSUES.md I-132)
        let serbian = tokens_key.open(r"Laprdus_206_sr_stojan\Attributes").unwrap().get_string("Language").unwrap();
        assert!(serbian.starts_with("81A;241A;281A;"), "{serbian}");
        assert_eq!(
            (baba.get_string("Gender").unwrap(), baba.get_string("Age").unwrap()),
            ("Female".into(), "Senior".into())
        );
        let stojan = tokens_key.open("Laprdus_106_hr_stojan").unwrap();
        assert_eq!(
            (stojan.get_string("VoiceId").unwrap(), stojan.get_string("Language").unwrap()),
            ("stojan".into(), "hr".into())
        );
        assert!(tokens_key.open(r"Laprdus_400_sl_zvonko\Attributes").unwrap().get_string("VendorPreferred").is_ok());
        let janusz = tokens_key.open(r"Laprdus_500_pl_zvonko\Attributes").unwrap();
        assert_eq!(
            (janusz.get_string("Name").unwrap(), janusz.get_string("Language").unwrap()),
            ("Laprdus Janusz - Polish".into(), "415;15".into())
        );
        // English: no Laprdus voice is the preferred one
        let michael = tokens_key.open(r"Laprdus_700_en_us_zvonko\Attributes").unwrap();
        assert_eq!(michael.get_string("Name").unwrap(), "Laprdus Michael - English (United States)");
        assert!(michael.get_string("VendorPreferred").is_err());

        // Again: the same tokens; then all of ours away
        register(&tokens_key, CLSID).expect("registered again");
        assert_eq!(tokens_key.keys().unwrap().count(), 90);
        remove(&tokens_key, CLSID, |_| false).expect("removed");
        assert_eq!(tokens_key.keys().unwrap().collect::<Vec<_>>(), ["Other"]);
        windows_registry::CURRENT_USER.remove_tree(&root).unwrap();
    }

    /// Every old token moves to a token of this version: the voice it named
    /// (an old id through the aliases) in the language it spoke.
    #[test]
    fn every_old_token_moves_to_its_voice_in_its_language() {
        let tokens = tokens();
        let (language_of, voice_of): (Vec<_>, Vec<_>) = [
            ("LaprdusJosip", "hr", "josip"),
            ("LaprdusVlado", "sr", "vlado"),
            ("LaprdusDetence", "hr", "detence"),
            ("LaprdusBaba", "hr", "baba"),
            ("LaprdusDjedo", "sr", "djedo"),
            ("LaprdusDjed", "sr", "djed"),
            ("LaprdusZvonko", "hr", "zvonko"),
            ("LaprdusStojan", "sr", "stojan"),
            ("LaprdusMirsad", "bs", "mirsad"),
            ("LaprdusOrguljas", "hr", "orguljas"),
            ("LaprdusKlapa", "hr", "klapa"),
            ("LaprdusTrubac", "sr", "trubac"),
            ("LaprdusHarmonikas", "sr", "harmonikas"),
            ("LaprdusSevdalija", "bs", "sevdalija"),
            ("LaprdusSazlija", "bs", "sazlija"),
            ("LaprdusPjevac", "hr", "pjevac"),
            ("LaprdusPevac", "sr", "pevac"),
            ("LaprdusSolist", "bs", "solist"),
            ("LaprdusBecarac", "hr", "becarac"),
            ("LaprdusCroatian", "hr", DEFAULT_VOICE_ID),
            ("LaprdusSerbian", "sr", DEFAULT_VOICE_ID),
            ("LaprdusBosnian", "bs", DEFAULT_VOICE_ID),
            ("LaprdusSlovenian", "sl", DEFAULT_VOICE_ID),
            ("LaprdusPolish", "pl", DEFAULT_VOICE_ID),
        ]
        .into_iter()
        .map(|(old, language, id)| ((old, language), (old, id)))
        .unzip();
        assert_eq!(OLD_TOKENS.len(), language_of.len());
        for (old, new) in OLD_TOKENS {
            let token = tokens.iter().find(|token| token.key == new).unwrap_or_else(|| panic!("{old}: no {new}"));
            let language = language_of.iter().find(|(key, _)| *key == old).unwrap().1;
            let id = voice_of.iter().find(|(key, _)| *key == old).unwrap().1;
            assert_eq!(token.language.short_code(), language, "{old}");
            assert_eq!(token.voice.id, voice::find(id).unwrap().id, "{old}");
        }
    }

    /// The installer and the NVDA add-on move the same old tokens to the
    /// same tokens as [`OLD_TOKENS`].
    #[test]
    fn the_installer_and_the_nvda_add_on_carry_the_old_tokens() {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../..");
        let read = |path: &str| std::fs::read_to_string(root.join(path)).unwrap_or_else(|e| panic!("{path}: {e}"));
        // The quoted words of every line that starts with `start`: the old key
        // and the new one
        let pairs = |text: &str, start: &str, quote: char| -> Vec<(String, String)> {
            let mut found: Vec<(String, String)> = text
                .lines()
                .filter(|line| line.trim_start().starts_with(start))
                .map(|line| {
                    let words: Vec<&str> = line.split(quote).skip(1).step_by(2).collect();
                    assert_eq!(words.len(), 2, "{line}");
                    (words[0].to_ascii_lowercase(), words[1].to_owned())
                })
                .collect();
            found.sort();
            found
        };
        let mut expected: Vec<(String, String)> =
            OLD_TOKENS.iter().map(|(old, new)| (old.to_ascii_lowercase(), (*new).to_owned())).collect();
        expected.sort();
        let installer = read("installers/windows/laprdus_sapi5.iss");
        assert_eq!(
            pairs(&installer, "AddToken(Olds, News, '", '\''),
            expected,
            "MoveDefaultVoice of laprdus_sapi5.iss"
        );
        let add_on = read("src/platform/windows/nvda/addon/installTasks.py");
        assert_eq!(pairs(&add_on, "\"laprdus", '"'), expected, "_OLD_SAPI5_TOKENS of installTasks.py");
    }

    #[test]
    fn a_token_without_a_voice_speaks_with_the_default_voice() {
        assert_eq!(voice_of(None).id, "zvonko");
        assert_eq!(voice_of(Some("djed")).id, "djedo");
        assert_eq!(voice_of(Some("nobody")).id, "zvonko");
    }
}
