//! The SAPI5 voice tokens: one for every voice in every language it speaks
//! (the maintainer's request of 2026-12-01), named "Laprdus <name> -
//! <language>": "Laprdus Krešimir - Croatian", "Laprdus Boštjan - Slovenian",
//! "Laprdus Đedo - Serbian", "Laprdus Janusz - Polish". 17 in Croatian,
//! Serbian and Bosnian, 13 in Slovenian and in Polish (the recorded voices
//! do not speak them).
//!
//! The registration of the library writes them (`DllRegisterServer`, which
//! the installer calls for both libraries: each writes the registry view of
//! its own architecture), so a new voice, name or language needs no change of
//! the installer. A token's key is plain ASCII and stays the same as long as
//! the order of the voices and of the languages does:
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
    pub fn preferred(&self) -> bool {
        self.voice.id == DEFAULT_VOICE_ID
    }
}

/// Every token, by language and then with the default voice first and the
/// others in the order of the registry.
pub fn tokens() -> Vec<Token> {
    let mut tokens = Vec::new();
    for (number, language) in Language::ALL.into_iter().enumerate() {
        for (index, voice) in VOICES.iter().copied().enumerate() {
            let Some(name) = voice.name_in(language) else { continue };
            let rank = if voice.id == DEFAULT_VOICE_ID { 0 } else { index + 1 };
            tokens.push(Token {
                key: format!("Laprdus_{}{rank:02}_{}_{}", number + 1, language.short_code(), voice.id),
                name: format!("Laprdus {name} - {}", language.english_name()),
                voice,
                language,
            });
        }
    }
    tokens.sort_by(|a, b| a.key.cmp(&b.key));
    tokens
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
        attributes.set_string("Language", format!("{:X}", token.language.lcid()))?;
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
        assert_eq!(tokens.len(), 77);
        let count = |language| tokens.iter().filter(|token| token.language == language).count();
        assert_eq!(Language::ALL.map(count), [17, 17, 17, 13, 13]);
        let token = |key: &str| tokens.iter().find(|token| token.key == key).unwrap_or_else(|| panic!("{key}"));
        assert_eq!(token("Laprdus_100_hr_zvonko").name, "Laprdus Zvonko - Croatian");
        assert_eq!(token("Laprdus_106_hr_stojan").name, "Laprdus Krešimir - Croatian");
        assert_eq!(token("Laprdus_400_sl_zvonko").name, "Laprdus Boštjan - Slovenian");
        assert_eq!(token("Laprdus_204_sr_djedo").name, "Laprdus Đedo - Serbian");
        assert_eq!(token("Laprdus_409_sl_dalmacija_klapa").name, "Laprdus Dalmacija Klapa - Slovenian");
        assert_eq!(token("Laprdus_500_pl_zvonko").name, "Laprdus Janusz - Polish");
        assert_eq!(token("Laprdus_506_pl_stojan").name, "Laprdus Franciszek - Polish");
        assert_eq!(token("Laprdus_507_pl_mirsad").name, "Laprdus Piotr - Polish");
        assert!(!tokens.iter().any(|token| token.language == Language::Slovenian && !token.voice.is_formant()));
        assert!(!tokens.iter().any(|token| token.language == Language::Polish && !token.voice.is_formant()));
        // Each language begins with the default voice; keys and names are unique
        for language in Language::ALL {
            let first = tokens.iter().find(|token| token.language == language).unwrap();
            assert!(first.preferred(), "{language:?}");
        }
        let mut keys: Vec<&str> = tokens.iter().map(|token| token.key.as_str()).collect();
        let mut names: Vec<&str> = tokens.iter().map(|token| token.name.as_str()).collect();
        keys.dedup();
        names.sort();
        names.dedup();
        assert_eq!((keys.len(), names.len()), (77, 77));
        assert!(keys.iter().all(|key| key.is_ascii() && !key.contains(['\\', ' '])));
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
        assert_eq!(keys.len(), 78, "{keys:?}");
        assert!(keys.contains(&"Other".to_owned()) && !keys.contains(&"LaprdusCroatian".to_owned()));
        let baba = tokens_key.open(r"Laprdus_303_bs_baba\Attributes").unwrap();
        assert_eq!(baba.get_string("Name").unwrap(), "Laprdus Baba - Bosnian");
        assert_eq!(baba.get_string("Language").unwrap(), "141A");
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
            ("Laprdus Janusz - Polish".into(), "415".into())
        );

        // Again: the same tokens; then all of ours away
        register(&tokens_key, CLSID).expect("registered again");
        assert_eq!(tokens_key.keys().unwrap().count(), 78);
        remove(&tokens_key, CLSID, |_| false).expect("removed");
        assert_eq!(tokens_key.keys().unwrap().collect::<Vec<_>>(), ["Other"]);
        windows_registry::CURRENT_USER.remove_tree(&root).unwrap();
    }

    #[test]
    fn a_token_without_a_voice_speaks_with_the_default_voice() {
        assert_eq!(voice_of(None).id, "zvonko");
        assert_eq!(voice_of(Some("djed")).id, "djedo");
        assert_eq!(voice_of(Some("nobody")).id, "zvonko");
    }
}
