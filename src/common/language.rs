//! The languages of the engine.
//!
//! The language (letter-to-sound rules, accent lexicon, letter names, number
//! words) is chosen separately from the voice. A voice's own language is the
//! one it speaks until the host asks for another; which languages a voice
//! speaks, and under which name, is in `voice.rs`.

/// A language of the engine. The order is that of the C API's language list.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Language {
    #[default]
    Croatian,
    Serbian,
    Bosnian,
    Slovenian,
    Polish,
    /// Latin American Spanish, one profile for every region
    /// (`languages/es`).
    Spanish,
    /// English in the reference accent General American (`languages/en`).
    EnglishUs,
    /// English in the reference accent Standard Southern British.
    EnglishGb,
    /// English in the reference accent General Australian.
    EnglishAu,
}

impl Language {
    /// How many languages there are.
    pub const COUNT: usize = 9;
    pub const ALL: [Language; Self::COUNT] = [
        Self::Croatian,
        Self::Serbian,
        Self::Bosnian,
        Self::Slovenian,
        Self::Polish,
        Self::Spanish,
        Self::EnglishUs,
        Self::EnglishGb,
        Self::EnglishAu,
    ];

    /// The three English reference accents.
    pub const ENGLISH: [Language; 3] = [Self::EnglishUs, Self::EnglishGb, Self::EnglishAu];

    /// One language for each set of dictionary files (`user_sl.json`,
    /// `accents_en.json`; [`dictionary_code`](Self::dictionary_code)): the
    /// three English accents share one set, and the first of them stands for
    /// it here.
    pub const DICTIONARIES: [Language; 7] =
        [Self::Croatian, Self::Serbian, Self::Bosnian, Self::Slovenian, Self::Polish, Self::Spanish, Self::EnglishUs];

    /// Language and region: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL",
    /// "es-419" (419 is the UN M49 code of Latin America and the Caribbean,
    /// RFC 5646 2.2.4), "en-US", "en-GB", "en-AU".
    pub fn code(self) -> &'static str {
        match self {
            Self::Croatian => "hr-HR",
            Self::Serbian => "sr-RS",
            Self::Bosnian => "bs-BA",
            Self::Slovenian => "sl-SI",
            Self::Polish => "pl-PL",
            Self::Spanish => "es-419",
            Self::EnglishUs => "en-US",
            Self::EnglishGb => "en-GB",
            Self::EnglishAu => "en-AU",
        }
    }

    /// The short code a platform's keys and a host's options name the
    /// language by: the ISO 639-1 code alone, "hr", "sr", "bs", "sl", "pl",
    /// "es", and for English, which is three languages here, the code with
    /// its region, "en_us", "en_gb", "en_au". The files of a language's
    /// dictionaries are named by [`dictionary_code`](Self::dictionary_code).
    pub fn short_code(self) -> &'static str {
        match self {
            Self::EnglishUs => "en_us",
            Self::EnglishGb => "en_gb",
            Self::EnglishAu => "en_au",
            _ => &self.code()[..2],
        }
    }

    /// The code in the names of a language's dictionary files (`user_sl.json`,
    /// `emoji_en.json`, `accents_en.json`) and of its data folder: the ISO
    /// 639-1 code. The three English accents share one set of files; an entry
    /// may be for some of them alone.
    pub fn dictionary_code(self) -> &'static str {
        &self.code()[..2]
    }

    /// The languages a dictionary entry's tag is for (`"languages": ["en",
    /// "sl"]`): every language of a dictionary code ("en" is the three
    /// English accents), else the one [`parse`](Self::parse) finds ("en-GB",
    /// "Slovenian"); none for a tag that names no language.
    pub fn tagged(tag: &str) -> impl Iterator<Item = Self> {
        let code = tag.trim().to_ascii_lowercase();
        let shared: Vec<Self> = Self::ALL.into_iter().filter(|language| language.dictionary_code() == code).collect();
        let one = if shared.is_empty() { Self::parse(tag) } else { None };
        shared.into_iter().chain(one)
    }

    /// Whether the language is English in one of its accents.
    pub fn is_english(self) -> bool {
        matches!(self, Self::EnglishUs | Self::EnglishGb | Self::EnglishAu)
    }

    /// Windows language identifier (Serbian and Bosnian: Latin script;
    /// Spanish: es-419, [MS-LCID] 2.2, Windows 8.1 and later).
    pub fn lcid(self) -> u16 {
        self.lcids()[0]
    }

    /// Every Windows language identifier of the language, whatever its script
    /// and country, the one it goes by first: Windows has eleven for Serbian
    /// alone, and names today's Serbian 0x241A (sr-Latn-RS) or 0x281A
    /// (sr-Cyrl-RS), not the 0x081A of the time of Serbia and Montenegro
    /// (ISSUES.md I-132).
    pub fn lcids(self) -> &'static [u16] {
        match self {
            Self::Croatian => &[0x041A, 0x101A, 0x001A], // hr-HR, hr-BA, hr
            // sr-Latn-CS, sr-Latn-RS, sr-Cyrl-RS, sr-Cyrl-CS, sr-*-BA, sr-*-ME, sr-Cyrl, sr-Latn, sr
            Self::Serbian => &[0x081A, 0x241A, 0x281A, 0x0C1A, 0x181A, 0x1C1A, 0x2C1A, 0x301A, 0x6C1A, 0x701A, 0x7C1A],
            Self::Bosnian => &[0x141A, 0x201A, 0x641A, 0x681A, 0x781A], // bs-*-BA, bs-Cyrl, bs-Latn, bs
            Self::Slovenian => &[0x0424, 0x0024],                       // sl-SI, sl
            // Every region is one profile, as in parse(): es-419, es-ES, es-MX, es-US, and the rest
            Self::Spanish => &[
                0x580A, 0x0C0A, 0x080A, 0x540A, 0x040A, 0x100A, 0x140A, 0x180A, 0x1C0A, 0x200A, 0x240A, 0x280A, 0x2C0A,
                0x300A, 0x340A, 0x380A, 0x3C0A, 0x400A, 0x440A, 0x480A, 0x4C0A, 0x500A, 0x5C0A, 0x000A,
            ],
            // The accent nearest to the region, as english_of_region()
            Self::EnglishUs => &[0x0409, 0x1009, 0x3409, 0x0009], // en-US, en-CA, en-PH, en
            // en-GB, en-IE, en-ZA, en-JM, en-029, en-BZ, en-TT, en-ZW, en-HK, en-IN, en-MY, en-SG
            Self::EnglishGb => {
                &[0x0809, 0x1809, 0x1C09, 0x2009, 0x2409, 0x2809, 0x2C09, 0x3009, 0x3C09, 0x4009, 0x4409, 0x4809]
            }
            Self::EnglishAu => &[0x0C09, 0x1409], // en-AU, en-NZ
            Self::Polish => &[0x0415, 0x0015],    // pl-PL, pl
        }
    }

    /// The language of a Windows language identifier. Croatian, Serbian and
    /// Bosnian share the primary language 0x1A, so only the whole identifier
    /// tells them apart.
    pub fn from_lcid(lcid: u16) -> Option<Self> {
        // An identifier of a region that is not in the lists is still its language
        match Self::ALL.into_iter().find(|language| language.lcids().contains(&lcid)) {
            None if lcid & 0x3FF == 0x0A => Some(Self::Spanish),
            None if lcid & 0x3FF == 0x09 => Some(Self::EnglishUs),
            found => found,
        }
    }

    pub fn english_name(self) -> &'static str {
        match self {
            Self::Croatian => "Croatian",
            Self::Serbian => "Serbian",
            Self::Bosnian => "Bosnian",
            Self::Slovenian => "Slovenian",
            Self::Polish => "Polish",
            Self::Spanish => "Spanish",
            Self::EnglishUs => "English (United States)",
            Self::EnglishGb => "English (United Kingdom)",
            Self::EnglishAu => "English (Australia)",
        }
    }

    /// The language's own name of itself (Latin script).
    pub fn native_name(self) -> &'static str {
        match self {
            Self::Croatian => "Hrvatski",
            Self::Serbian => "Srpski",
            Self::Bosnian => "Bosanski",
            Self::Slovenian => "Slovenščina",
            Self::Polish => "Polski",
            Self::Spanish => "Español",
            Self::EnglishUs => "English (United States)",
            Self::EnglishGb => "English (United Kingdom)",
            Self::EnglishAu => "English (Australia)",
        }
    }

    /// Whether the letters of the language may be spelled by their sounds:
    /// Croatian, Serbian, Bosnian and Slovenian, whose spelling is phonemic.
    /// Polish, Spanish and English are spelled by the names of their letters
    /// in every spelling mode, and the settings screens hide the switch while
    /// one of them is the language chosen.
    pub fn spells_by_sound(self) -> bool {
        crate::languages::rules(self).letter_sounds()
    }

    /// The English accent of a region, given as the region subtag of a
    /// language tag in any case ("US", "gb", "AU"; "UK" is taken for GB).
    /// For a region that is none of the three, the reference accent nearest
    /// to how English is taught and spoken there, by the table below: **an
    /// unvalidated choice**, made so that such a system gets English at all,
    /// not a claim that Canadian is American or that New Zealand English is
    /// Australian. `None` for a region the table does not have.
    pub fn english_of_region(region: &str) -> Option<Self> {
        // Rhotic North American English and the Philippines with American;
        // New Zealand and the Pacific with Australian; Ireland, South Asia,
        // Africa, Singapore, Hong Kong and the Caribbean with British.
        const NEAREST: [(&str, Language); 24] = [
            ("US", Language::EnglishUs),
            ("GB", Language::EnglishGb),
            ("UK", Language::EnglishGb),
            ("AU", Language::EnglishAu),
            ("CA", Language::EnglishUs),
            ("PH", Language::EnglishUs),
            ("PR", Language::EnglishUs),
            ("NZ", Language::EnglishAu),
            ("FJ", Language::EnglishAu),
            ("PG", Language::EnglishAu),
            ("IE", Language::EnglishGb),
            ("IN", Language::EnglishGb),
            ("PK", Language::EnglishGb),
            ("ZA", Language::EnglishGb),
            ("NG", Language::EnglishGb),
            ("KE", Language::EnglishGb),
            ("GH", Language::EnglishGb),
            ("SG", Language::EnglishGb),
            ("MY", Language::EnglishGb),
            ("HK", Language::EnglishGb),
            ("MT", Language::EnglishGb),
            ("JM", Language::EnglishGb),
            ("TT", Language::EnglishGb),
            ("ZW", Language::EnglishGb),
        ];
        NEAREST.iter().find(|(known, _)| known.eq_ignore_ascii_case(region)).map(|&(_, language)| language)
    }

    /// The region of a language tag: the first subtag of two letters after
    /// the language ("en-US", "en_GB.UTF-8", "en-Latn-AU"; "001" and "150"
    /// are no regions here).
    fn region_of(tag: &str) -> Option<&str> {
        tag.split(['-', '_', '.', '@'])
            .skip(1)
            .find(|subtag| subtag.len() == 2 && subtag.bytes().all(|b| b.is_ascii_alphabetic()))
    }

    /// The region of the system as the environment names it (`LC_ALL`,
    /// `LC_MESSAGES`, `LANG`, the first that is set: "en_AU.UTF-8" is "AU"),
    /// for [`resolve`](Self::resolve) on Linux and macOS. `None` where none
    /// of them names a region, as on Windows; a platform with an interface
    /// of its own for the region (Android, Apple, NVDA) passes that instead.
    pub fn system_region() -> Option<String> {
        ["LC_ALL", "LC_MESSAGES", "LANG"]
            .into_iter()
            .filter_map(|name| std::env::var(name).ok())
            .find(|value| !value.is_empty())
            .and_then(|value| Self::region_of(&value).map(str::to_ascii_uppercase))
    }

    /// Whether a tag or name says English without saying which: "en", "eng",
    /// "en-001", "English"; and with a region none of the reference accents
    /// is near ("en-XX").
    pub fn is_english_without_accent(tag: &str) -> bool {
        let subtag = tag.split(['-', '_', '.', '@']).next().unwrap_or_default();
        if subtag.eq_ignore_ascii_case("en") || subtag.eq_ignore_ascii_case("eng") {
            return Self::region_of(tag).and_then(Self::english_of_region).is_none();
        }
        tag.eq_ignore_ascii_case("english")
    }

    /// The language a host asked for by `tag`, where English without a region
    /// is the user's own choice among the three accents.
    ///
    /// The maintainer's order of 2026-12-08: English with a region is that
    /// region's accent ([`english_of_region`](Self::english_of_region));
    /// English alone is `chosen`, the English the user chose in the settings,
    /// when there is one; else the accent of `system_region`, the region of
    /// the system, when it is the United States, the United Kingdom or
    /// Australia; else General American. Every other tag is what
    /// [`parse`](Self::parse) says.
    pub fn resolve(tag: &str, chosen: Option<Language>, system_region: Option<&str>) -> Option<Self> {
        if !Self::is_english_without_accent(tag) {
            return Self::parse(tag);
        }
        let own = |region: &str| ["US", "GB", "UK", "AU"].iter().any(|known| known.eq_ignore_ascii_case(region));
        chosen
            .filter(|language| language.is_english())
            .or_else(|| system_region.filter(|region| own(region)).and_then(Self::english_of_region))
            .or(Some(Self::EnglishUs))
    }

    /// Parses a language tag or name in any case: "hr", "hr-HR", "hr_HR",
    /// "hrv", "sr-Latn-RS", "sr-Cyrl", "srp", "bs", "bos", "sl", "sl-SI",
    /// "slv", "pl", "pl-PL", "pol", "Croatian", "hrvatski", "Slovenian",
    /// "Slovene", "slovenščina", "Polish", "polski", "es", "es-419", "spa",
    /// "Spanish", "español", "en-US", "en_GB", "en-AU", "en_us",
    /// "English (Australia)". Only the first subtag of a tag counts: "es-MX",
    /// "es-PA" and "es-ES" are the one Spanish profile there is, not
    /// pronunciations of their own; but for English, whose region chooses the
    /// accent, English without a region ("en", "eng", "English") is General
    /// American here, and [`resolve`](Self::resolve) is what a host that
    /// knows the user's choice calls.
    pub fn parse(tag: &str) -> Option<Self> {
        const NAMES: [(&str, Language); 33] = [
            ("polish", Language::Polish),
            ("polski", Language::Polish),
            ("croatian", Language::Croatian),
            ("hrvatski", Language::Croatian),
            ("serbian", Language::Serbian),
            ("srpski", Language::Serbian),
            ("bosnian", Language::Bosnian),
            ("bosanski", Language::Bosnian),
            ("slovenian", Language::Slovenian),
            ("slovene", Language::Slovenian),
            ("slovenski", Language::Slovenian),
            ("slovensko", Language::Slovenian),
            ("slovenscina", Language::Slovenian),
            ("slovenščina", Language::Slovenian),
            ("spanish", Language::Spanish),
            ("español", Language::Spanish),
            ("espanol", Language::Spanish),
            ("castellano", Language::Spanish),
            ("english", Language::EnglishUs),
            ("english (united states)", Language::EnglishUs),
            ("english (us)", Language::EnglishUs),
            ("american english", Language::EnglishUs),
            ("us english", Language::EnglishUs),
            ("english (united kingdom)", Language::EnglishGb),
            ("english (uk)", Language::EnglishGb),
            ("english (gb)", Language::EnglishGb),
            ("british english", Language::EnglishGb),
            ("uk english", Language::EnglishGb),
            ("english (australia)", Language::EnglishAu),
            ("english (au)", Language::EnglishAu),
            ("australian english", Language::EnglishAu),
            ("english (great britain)", Language::EnglishGb),
            ("australian", Language::EnglishAu),
        ];
        let subtag = tag.split(['-', '_', '.', '@']).next().unwrap_or_default().to_ascii_lowercase();
        match subtag.as_str() {
            "hr" | "hrv" => Some(Self::Croatian),
            "sr" | "srp" => Some(Self::Serbian),
            "bs" | "bos" => Some(Self::Bosnian),
            "sl" | "slv" => Some(Self::Slovenian),
            "pl" | "pol" => Some(Self::Polish),
            "es" | "spa" => Some(Self::Spanish),
            "en" | "eng" => Some(Self::region_of(tag).and_then(Self::english_of_region).unwrap_or(Self::EnglishUs)),
            code if code.len() == 2 || code.len() == 3 => None,
            _ => {
                let name = tag.to_ascii_lowercase();
                NAMES.iter().find(|(known, _)| *known == name).map(|&(_, language)| language)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Language::{self, *};

    #[test]
    fn windows_language_identifiers() {
        for language in Language::ALL {
            assert_eq!(Language::from_lcid(language.lcid()), Some(language));
        }
        for lcid in [0x241A, 0x281A, 0x0C1A, 0x181A, 0x7C1A] {
            assert_eq!(Language::from_lcid(lcid), Some(Serbian), "{lcid:#06X}");
        }
        assert_eq!((Language::from_lcid(0x101A), Language::from_lcid(0x201A)), (Some(Croatian), Some(Bosnian)));
        assert_eq!(Language::from_lcid(0x0015), Some(Polish));
        for (lcid, accent) in [(0x0009, EnglishUs), (0x1009, EnglishUs), (0x1809, EnglishGb), (0x1409, EnglishAu)] {
            assert_eq!(Language::from_lcid(lcid), Some(accent), "{lcid:#06X}");
        }
        for lcid in [0x000A, 0x040A, 0x0C0A, 0x080A, 0x2C0A] {
            assert_eq!(Language::from_lcid(lcid), Some(Spanish), "{lcid:#06X}");
        }
        for lcid in [0, 0x0407, 0x0807, 0x1000, 0x042F] {
            assert_eq!(Language::from_lcid(lcid), None, "{lcid:#06X}");
        }
    }

    #[test]
    fn tags_and_names() {
        for (tag, language) in [
            ("hr", Croatian),
            ("HR-hr", Croatian),
            ("hrv", Croatian),
            ("sr-Latn-RS", Serbian),
            ("sr_RS.UTF-8", Serbian),
            ("srp", Serbian),
            ("bs", Bosnian),
            ("BOS", Bosnian),
            ("sl-SI", Slovenian),
            ("slv", Slovenian),
            ("Croatian", Croatian),
            ("hrvatski", Croatian),
            ("Slovene", Slovenian),
            ("slovenščina", Slovenian),
            ("pl", Polish),
            ("pl-PL", Polish),
            ("PL_pl.UTF-8", Polish),
            ("pol", Polish),
            ("Polish", Polish),
            ("POLSKI", Polish),
            ("es", Spanish),
            ("es-419", Spanish),
            ("es_419.UTF-8", Spanish),
            ("es-MX", Spanish),
            ("es-PA", Spanish),
            ("es-ES", Spanish),
            ("spa", Spanish),
            ("Spanish", Spanish),
            ("español", Spanish),
        ] {
            assert_eq!(Language::parse(tag), Some(language), "{tag}");
        }
        for tag in ["", "bo", "srb", "sla", "deutsch", "hrvatski-HR", "po", "plk", "polska", "de-US"] {
            assert_eq!(Language::parse(tag), None, "{tag}");
        }
        assert_eq!((Slovenian.short_code(), Slovenian.lcid(), Bosnian.code()), ("sl", 0x0424, "bs-BA"));
        assert_eq!((Polish.code(), Polish.short_code(), Polish.lcid()), ("pl-PL", "pl", 0x0415));
        assert_eq!((Polish.english_name(), Polish.native_name()), ("Polish", "Polski"));
        assert_eq!((Spanish.short_code(), Spanish.lcid(), Spanish.code()), ("es", 0x580A, "es-419"));
        assert_eq!(Language::ALL.map(|language| language as usize), [0, 1, 2, 3, 4, 5, 6, 7, 8]);
    }

    /// The region of an English tag chooses the accent, and each of the three
    /// is a language of its own with its own codes.
    #[test]
    fn english_is_three_languages() {
        for (tag, language) in [
            ("en-US", EnglishUs),
            ("en_US.UTF-8", EnglishUs),
            ("EN-us", EnglishUs),
            ("en_us", EnglishUs),
            ("eng-US", EnglishUs),
            ("en-GB", EnglishGb),
            ("en_gb", EnglishGb),
            ("en-UK", EnglishGb),
            ("en-Latn-GB", EnglishGb),
            ("en-AU", EnglishAu),
            ("en_AU@euro", EnglishAu),
            ("English (United States)", EnglishUs),
            ("english (united kingdom)", EnglishGb),
            ("English (Australia)", EnglishAu),
            ("British English", EnglishGb),
            // Without a region: General American, the last resort
            ("en", EnglishUs),
            ("eng", EnglishUs),
            ("en-001", EnglishUs),
            ("English", EnglishUs),
            // The nearest reference accent of another region
            ("en-CA", EnglishUs),
            ("en-NZ", EnglishAu),
            ("en-IE", EnglishGb),
            ("en-IN", EnglishGb),
            ("en-ZA", EnglishGb),
        ] {
            assert_eq!(Language::parse(tag), Some(language), "{tag}");
        }
        let codes = Language::ENGLISH.map(|language| (language.code(), language.short_code(), language.lcid()));
        assert_eq!(codes, [("en-US", "en_us", 0x0409), ("en-GB", "en_gb", 0x0809), ("en-AU", "en_au", 0x0C09)]);
        assert!(Language::ENGLISH.iter().all(|language| language.dictionary_code() == "en" && language.is_english()));
        // A dictionary entry's tag: "en" is every accent, a region one
        assert_eq!(Language::tagged("en").collect::<Vec<_>>(), Language::ENGLISH.to_vec());
        assert_eq!(Language::tagged("en-GB").collect::<Vec<_>>(), [Language::EnglishGb]);
        assert_eq!(Language::tagged("SL").collect::<Vec<_>>(), [Language::Slovenian]);
        assert_eq!(Language::tagged("Croatian").collect::<Vec<_>>(), [Language::Croatian]);
        assert_eq!(Language::tagged("xx").count(), 0);
        assert_eq!(Language::ALL[..4], [Croatian, Serbian, Bosnian, Slovenian]);
        // Every language is found again by each of its codes and names.
        for language in Language::ALL {
            for name in [language.code(), language.short_code(), language.english_name(), language.native_name()] {
                assert_eq!(Language::parse(name), Some(language), "{name}");
            }
        }
    }

    /// English without a region: the user's choice, then the system's region
    /// when it is one of the three, then General American.
    #[test]
    fn english_without_a_region_is_the_users_choice() {
        for tag in ["en", "eng", "English", "en-001", "EN", "en-XX"] {
            assert_eq!(Language::resolve(tag, Some(EnglishAu), Some("GB")), Some(EnglishAu), "{tag}");
            assert_eq!(Language::resolve(tag, None, Some("GB")), Some(EnglishGb), "{tag}");
            assert_eq!(Language::resolve(tag, None, Some("au")), Some(EnglishAu), "{tag}");
            // A system elsewhere does not choose: Croatia, Canada
            assert_eq!(Language::resolve(tag, None, Some("HR")), Some(EnglishUs), "{tag}");
            assert_eq!(Language::resolve(tag, None, Some("CA")), Some(EnglishUs), "{tag}");
            assert_eq!(Language::resolve(tag, None, None), Some(EnglishUs), "{tag}");
            // A choice that is no English is no choice
            assert_eq!(Language::resolve(tag, Some(Croatian), None), Some(EnglishUs), "{tag}");
        }
        // A region in the tag wins over both
        assert_eq!(Language::resolve("en-GB", Some(EnglishAu), Some("US")), Some(EnglishGb));
        assert_eq!(Language::resolve("en-NZ", Some(EnglishUs), Some("US")), Some(EnglishAu));
        // Other languages are untouched
        assert_eq!(Language::resolve("hr-HR", Some(EnglishAu), Some("AU")), Some(Croatian));
        assert_eq!(Language::resolve("sl", None, None), Some(Slovenian));
        assert_eq!(Language::resolve("de", Some(EnglishAu), None), None);
    }
}
