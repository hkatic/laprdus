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
}

impl Language {
    /// How many languages there are.
    pub const COUNT: usize = 5;
    pub const ALL: [Language; Self::COUNT] =
        [Self::Croatian, Self::Serbian, Self::Bosnian, Self::Slovenian, Self::Polish];

    /// Language and region: "hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL".
    pub fn code(self) -> &'static str {
        ["hr-HR", "sr-RS", "bs-BA", "sl-SI", "pl-PL"][self as usize]
    }

    /// ISO 639-1 code alone: "hr", "sr", "bs", "sl", "pl".
    pub fn short_code(self) -> &'static str {
        &self.code()[..2]
    }

    /// Windows language identifier (Serbian and Bosnian: Latin script).
    pub fn lcid(self) -> u16 {
        [0x041A, 0x081A, 0x141A, 0x0424, 0x0415][self as usize]
    }

    pub fn english_name(self) -> &'static str {
        ["Croatian", "Serbian", "Bosnian", "Slovenian", "Polish"][self as usize]
    }

    /// The language's own name of itself (Latin script).
    pub fn native_name(self) -> &'static str {
        ["Hrvatski", "Srpski", "Bosanski", "Slovenščina", "Polski"][self as usize]
    }

    /// Whether the letters of the language may be spelled by their sounds:
    /// Croatian, Serbian, Bosnian and Slovenian, whose spelling is phonemic.
    /// Polish is spelled by the names of its letters in every spelling mode,
    /// and the settings screens hide the switch while it is the language
    /// chosen.
    pub fn spells_by_sound(self) -> bool {
        crate::languages::rules(self).letter_sounds()
    }

    /// Parses a language tag or name in any case: "hr", "hr-HR", "hr_HR",
    /// "hrv", "sr-Latn-RS", "sr-Cyrl", "srp", "bs", "bos", "sl", "sl-SI",
    /// "slv", "pl", "pl-PL", "pol", "Croatian", "hrvatski", "Slovenian",
    /// "Slovene", "slovenščina", "Polish", "polski". Only the first subtag of
    /// a tag counts.
    pub fn parse(tag: &str) -> Option<Self> {
        const NAMES: [(&str, Language); 14] = [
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
        ];
        let subtag = tag.split(['-', '_', '.', '@']).next().unwrap_or_default().to_ascii_lowercase();
        match subtag.as_str() {
            "hr" | "hrv" => Some(Self::Croatian),
            "sr" | "srp" => Some(Self::Serbian),
            "bs" | "bos" => Some(Self::Bosnian),
            "sl" | "slv" => Some(Self::Slovenian),
            "pl" | "pol" => Some(Self::Polish),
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
        ] {
            assert_eq!(Language::parse(tag), Some(language), "{tag}");
        }
        for tag in ["", "en", "bo", "srb", "sla", "deutsch", "hrvatski-HR", "po", "plk", "polska"] {
            assert_eq!(Language::parse(tag), None, "{tag}");
        }
        assert_eq!((Slovenian.short_code(), Slovenian.lcid(), Bosnian.code()), ("sl", 0x0424, "bs-BA"));
        assert_eq!((Polish.code(), Polish.short_code(), Polish.lcid()), ("pl-PL", "pl", 0x0415));
        assert_eq!((Polish.english_name(), Polish.native_name()), ("Polish", "Polski"));
        assert_eq!(Language::ALL.map(|language| language as usize), [0, 1, 2, 3, 4]);
    }
}
