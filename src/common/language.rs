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
    /// Latin American Spanish, one profile for every region
    /// (`languages/es`).
    Spanish,
}

impl Language {
    /// How many languages there are.
    pub const COUNT: usize = 5;
    pub const ALL: [Language; Self::COUNT] =
        [Self::Croatian, Self::Serbian, Self::Bosnian, Self::Slovenian, Self::Spanish];

    /// Language and region: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "es-419" (419
    /// is the UN M49 code of Latin America and the Caribbean, RFC 5646 2.2.4).
    pub fn code(self) -> &'static str {
        ["hr-HR", "sr-RS", "bs-BA", "sl-SI", "es-419"][self as usize]
    }

    /// ISO 639-1 code alone: "hr", "sr", "bs", "sl", "es".
    pub fn short_code(self) -> &'static str {
        &self.code()[..2]
    }

    /// Windows language identifier (Serbian and Bosnian: Latin script;
    /// Spanish: es-419, [MS-LCID] 2.2, Windows 8.1 and later).
    pub fn lcid(self) -> u16 {
        [0x041A, 0x081A, 0x141A, 0x0424, 0x580A][self as usize]
    }

    /// The language of a Windows language identifier, whatever its script and
    /// country: Windows has eleven for Serbian alone, and names today's Serbian
    /// 0x241A (sr-Latn-RS) or 0x281A (sr-Cyrl-RS), not the 0x081A of the time
    /// of Serbia and Montenegro (ISSUES.md I-132). Croatian, Serbian and
    /// Bosnian share the primary language 0x1A, so only the whole identifier
    /// tells them apart.
    pub fn from_lcid(lcid: u16) -> Option<Self> {
        match lcid {
            0x001A | 0x041A | 0x101A => Some(Self::Croatian), // hr, hr-HR, hr-BA
            // sr-*-CS, sr-*-BA, sr-*-RS, sr-*-ME, sr-Cyrl, sr-Latn, sr
            0x081A | 0x0C1A | 0x181A | 0x1C1A | 0x241A | 0x281A | 0x2C1A | 0x301A | 0x6C1A | 0x701A | 0x7C1A => {
                Some(Self::Serbian)
            }
            0x141A | 0x201A | 0x641A | 0x681A | 0x781A => Some(Self::Bosnian), // bs-*-BA, bs-Cyrl, bs-Latn, bs
            0x0024 | 0x0424 => Some(Self::Slovenian),                          // sl, sl-SI
            // Every region is one profile, as in parse(): es, es-ES, es-MX, es-419 ...
            _ if lcid & 0x3FF == 0x0A => Some(Self::Spanish),
            _ => None,
        }
    }

    pub fn english_name(self) -> &'static str {
        ["Croatian", "Serbian", "Bosnian", "Slovenian", "Spanish"][self as usize]
    }

    /// The language's own name of itself (Latin script).
    pub fn native_name(self) -> &'static str {
        ["Hrvatski", "Srpski", "Bosanski", "Slovenščina", "Español"][self as usize]
    }

    /// Parses a language tag or name in any case: "hr", "hr-HR", "hr_HR",
    /// "hrv", "sr-Latn-RS", "sr-Cyrl", "srp", "bs", "bos", "sl", "sl-SI",
    /// "slv", "Croatian", "hrvatski", "Slovenian", "Slovene", "slovenščina",
    /// "es", "es-419", "spa", "Spanish", "español". Only the first subtag of
    /// a tag counts: "es-MX", "es-PA" and "es-ES" are the one Spanish
    /// profile there is, not pronunciations of their own.
    pub fn parse(tag: &str) -> Option<Self> {
        const NAMES: [(&str, Language); 16] = [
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
        ];
        let subtag = tag.split(['-', '_', '.', '@']).next().unwrap_or_default().to_ascii_lowercase();
        match subtag.as_str() {
            "hr" | "hrv" => Some(Self::Croatian),
            "sr" | "srp" => Some(Self::Serbian),
            "bs" | "bos" => Some(Self::Bosnian),
            "sl" | "slv" => Some(Self::Slovenian),
            "es" | "spa" => Some(Self::Spanish),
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
        for tag in ["", "en", "bo", "srb", "sla", "deutsch", "hrvatski-HR"] {
            assert_eq!(Language::parse(tag), None, "{tag}");
        }
        assert_eq!((Slovenian.short_code(), Slovenian.lcid(), Bosnian.code()), ("sl", 0x0424, "bs-BA"));
        assert_eq!((Spanish.short_code(), Spanish.lcid(), Spanish.code()), ("es", 0x580A, "es-419"));
    }
}
