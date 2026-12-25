//! Voices as a host lists them, and the list of all of them.
//!
//! A voice speaks the languages it has a name in (the maintainer's decision
//! of 2026-12-01). The formant voices speak every language under a name of
//! each (Zvonko is Milorad in Serbian, Senad in Bosnian, Boštjan in
//! Slovenian, Janusz in Polish, Mateo in Spanish); the singing presets speak
//! Croatian, Serbian, Bosnian, Slovenian and Polish under one name; the
//! recorded voices, Josip and the voices made of him, speak Croatian, Serbian
//! and Bosnian only. In a language the voice in use does
//! not speak, [`stand_in()`] speaks for it (`Engine::speaking_voice()`).
//! A voice's `language` is its native one, spoken until the host asks for
//! another. Names carry no language and no "Laprdus" prefix: the platforms
//! add what they need. Ids are plain ASCII (dj for đ, c for č and ć, s for
//! š, z for ž) so that no registry, settings file or locale object ever has
//! to carry a diacritic, and are the same in every language (`stojan` is
//! Krešimir in Croatian). The voices themselves are defined by their
//! languages (`languages/<code>/formant`, `languages/<code>/concatenative`).

use crate::formant::voice::FormantVoice;
use crate::language::Language;
use crate::languages::{bs, hr, sr};
use crate::params::FORMANT_NOMINAL_WPM;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Gender {
    Male,
    Female,
}

impl Gender {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Male => "Male",
            Self::Female => "Female",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Age {
    Child,
    Adult,
    Senior,
}

impl Age {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Child => "Child",
            Self::Adult => "Adult",
            Self::Senior => "Senior",
        }
    }
}

/// How a voice produces sound.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Synthesis {
    /// Recorded sounds from a packed data file, rendered by TD-PSOLA.
    Concatenative {
        data_file: &'static str,
        /// Words per minute at speed 1.0, measured on the same text as the
        /// formant voices.
        nominal_wpm: f32,
    },
    /// Synthesized by rule; no data file.
    Formant(&'static FormantVoice),
}

/// The languages of the singing presets. A new language is not added by
/// itself: whether the presets sing it is the maintainer's decision (Spanish
/// and English have none, December 2026).
pub static PRESET_LANGUAGES: [Language; 5] =
    [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian, Language::Polish];

/// One voice of the engine.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Voice {
    /// Internal id: "josip", "djedo", "lika_velebit"; the same in every
    /// language.
    pub id: &'static str,
    /// Name in the native language: "Josip", "Đedo", "Dalmacija Klapa",
    /// "Stojan"; [`name_in()`](Self::name_in) gives it in another.
    pub display_name: &'static str,
    /// A name per language, in the order of [`Language::ALL`], for a voice
    /// named differently in each (the formant voices); `None`: the display
    /// name in every language it speaks. A new language does not compile
    /// until these voices have a name in it.
    pub names: Option<&'static [&'static str; Language::COUNT]>,
    /// The languages the voice speaks; `None`: every language of the engine,
    /// later ones too.
    pub languages: Option<&'static [Language]>,
    /// Native language (the default; any language it speaks may be set).
    pub language: Language,
    pub gender: Gender,
    pub age: Age,
    /// The voice a derived voice or a singing preset is made of.
    pub base_voice_id: Option<&'static str>,
    /// Pitch multiplier of the voice's character: 1.0, 1.5 (child), 1.2, 0.75.
    pub base_pitch: f32,
    pub synthesis: Synthesis,
}

impl Voice {
    /// A recorded voice with a data file of its own, speaking `languages`.
    pub const fn recorded(
        id: &'static str,
        name: &'static str,
        language: Language,
        languages: &'static [Language],
        data_file: &'static str,
        nominal_wpm: f32,
    ) -> Self {
        Self {
            id,
            display_name: name,
            names: None,
            languages: Some(languages),
            language,
            gender: Gender::Male,
            age: Age::Adult,
            base_voice_id: None,
            base_pitch: 1.0,
            synthesis: Synthesis::Concatenative { data_file, nominal_wpm },
        }
    }

    /// A voice derived from this recorded one by a pitch of its character;
    /// it speaks the languages of its base voice.
    pub const fn derived(
        &self,
        id: &'static str,
        name: &'static str,
        gender: Gender,
        age: Age,
        base_pitch: f32,
    ) -> Self {
        Self { id, display_name: name, gender, age, base_voice_id: Some(self.id), base_pitch, ..*self }
    }

    /// A formant voice, speaking every language under its name in each
    /// (`names` in the order of [`Language::ALL`]).
    pub const fn formant(
        speaker: &'static FormantVoice,
        names: &'static [&'static str; Language::COUNT],
        language: Language,
    ) -> Self {
        Self {
            id: speaker.id,
            display_name: names[language as usize],
            names: Some(names),
            languages: None,
            language,
            gender: Gender::Male,
            age: Age::Adult,
            base_voice_id: None,
            base_pitch: 1.0,
            synthesis: Synthesis::Formant(speaker),
        }
    }

    /// A singing preset of this formant voice: the languages of
    /// [`PRESET_LANGUAGES`], one name.
    pub const fn preset(&self, speaker: &'static FormantVoice, name: &'static str) -> Self {
        Self {
            id: speaker.id,
            display_name: name,
            names: None,
            languages: Some(&PRESET_LANGUAGES),
            base_voice_id: Some(self.id),
            synthesis: Synthesis::Formant(speaker),
            ..*self
        }
    }

    /// Whether the voice speaks a language.
    pub fn speaks(&self, language: Language) -> bool {
        self.languages.is_none_or(|languages| languages.contains(&language))
    }

    /// The voice's name in a language it speaks ("Krešimir": stojan in
    /// Croatian); `None` in one it does not speak.
    pub fn name_in(&self, language: Language) -> Option<&'static str> {
        self.speaks(language).then(|| self.names.map_or(self.display_name, |names| names[language as usize]))
    }

    /// The languages the voice speaks, in the order of [`Language::ALL`].
    pub fn languages(&self) -> impl Iterator<Item = Language> + '_ {
        Language::ALL.into_iter().filter(|&language| self.speaks(language))
    }

    /// The formant voice that renders a formant voice or a singing preset.
    pub fn speaker(&self) -> Option<&'static FormantVoice> {
        match self.synthesis {
            Synthesis::Formant(speaker) => Some(speaker),
            Synthesis::Concatenative { .. } => None,
        }
    }

    pub fn is_formant(&self) -> bool {
        matches!(self.synthesis, Synthesis::Formant(_))
    }

    /// The data file of a recorded voice (a derived voice has its base
    /// voice's).
    pub fn data_file(&self) -> Option<&'static str> {
        match self.synthesis {
            Synthesis::Concatenative { data_file, .. } => Some(data_file),
            Synthesis::Formant(_) => None,
        }
    }

    /// Words per minute at speed 1.0 and acceleration 1.0, for showing rate
    /// limits in words per minute.
    pub fn nominal_wpm(&self) -> f32 {
        match self.synthesis {
            Synthesis::Concatenative { nominal_wpm, .. } => nominal_wpm,
            Synthesis::Formant(speaker) => FORMANT_NOMINAL_WPM * speaker.tempo,
        }
    }
}

/// Every voice, in the order hosts list them. New voices are appended: the
/// index is the rank of a voice's SAPI5 token (`src/platform/windows/sapi5/
/// src/tokens.rs`). Vlado, the second voice until 2026-12-01, is gone; the
/// ranks of the voices after Josip moved up by one then, before any release.
pub static VOICES: [&Voice; 17] = [
    &hr::concatenative::JOSIP,
    &hr::concatenative::DETENCE,
    &hr::concatenative::BABA,
    &hr::concatenative::DJEDO,
    &hr::formant::voices::ZVONKO,
    &sr::formant::voices::STOJAN,
    &bs::formant::voices::MIRSAD,
    &hr::formant::voices::ORGULJAS,
    &hr::formant::voices::DALMACIJA_KLAPA,
    &sr::formant::voices::TRUBAC,
    &sr::formant::voices::HARMONIKAS,
    &bs::formant::voices::SEVDALIJA,
    &bs::formant::voices::SAZLIJA,
    &hr::formant::voices::LIKA_VELEBIT,
    &sr::formant::voices::SOLUNAC,
    &bs::formant::voices::SARAJEVO_BEMBASA,
    &hr::formant::voices::BECARAC,
];

/// The voice of every language and platform until the user chooses another.
pub const DEFAULT_VOICE_ID: &str = "zvonko";

/// Ids of earlier versions, still accepted so that saved settings and
/// scripts keep working.
const ALIASES: [(&str, &str); 8] = [
    // Vlado was removed on 2026-12-01: a saved Vlado is Josip
    ("vlado", "josip"),
    ("djed", "djedo"),
    ("dijete", "detence"),
    ("baka", "baba"),
    ("klapa", "dalmacija_klapa"),
    ("pjevac", "lika_velebit"),
    ("pevac", "solunac"),
    ("solist", "sarajevo_bembasa"),
];

/// The voice with an id, or with the id an earlier version knew it by.
pub fn find(id: &str) -> Option<&'static Voice> {
    let id = ALIASES.iter().find(|(old, _)| *old == id).map_or(id, |&(_, id)| id);
    VOICES.iter().copied().find(|voice| voice.id == id)
}

/// A name in lower case with č, ć, đ, š, ž as c, c, dj, s, z: the way voice
/// ids are written.
fn ascii_fold(name: &str) -> String {
    name.chars()
        .flat_map(|c| match c {
            'Č' | 'č' | 'Ć' | 'ć' => vec!['c'],
            'Đ' | 'đ' => vec!['d', 'j'],
            'Š' | 'š' => vec!['s'],
            'Ž' | 'ž' => vec!['z'],
            _ => vec![c.to_ascii_lowercase()],
        })
        .collect()
}

/// The voice a client names: by id, an id of an earlier version, its name in
/// any language it speaks, or either without diacritics and in any case
/// ("Djed", "Solist", "Đedo", "ZVONKO", "Krešimir", "bostjan"). No two
/// voices share a name.
pub fn by_name(name: &str) -> Option<&'static Voice> {
    let wanted = ascii_fold(name);
    find(name).or_else(|| find(&wanted)).or_else(|| {
        VOICES.iter().copied().find(|voice| {
            voice.id.eq_ignore_ascii_case(name)
                || voice
                    .languages()
                    .filter_map(|language| voice.name_in(language))
                    .any(|known| known.to_lowercase() == name.to_lowercase() || ascii_fold(known) == wanted)
        })
    })
}

/// The voice of the first name in a list (`<voice name="...">` of SSML, names
/// apart by white space or commas) that is one of ours, and the language where
/// the name says it: as Windows lists the voices ("Laprdus Krešimir -
/// Croatian"), as Android does ("stojan-hr") or as Apple does
/// ("com.hrvojekatic.laprdus.stojan.hr").
pub fn by_names(names: &str) -> Option<(&'static Voice, Option<Language>)> {
    let one = |name: &str| {
        let name = name.trim();
        if name.is_empty() {
            return None;
        }
        if let Some(voice) = by_name(name) {
            return Some((voice, None));
        }
        let bare =
            name.strip_prefix("com.hrvojekatic.laprdus.").or_else(|| name.strip_prefix("Laprdus ")).unwrap_or(name);
        if let Some(voice) = by_name(bare) {
            return Some((voice, None));
        }
        [" - ", "-", "."].iter().find_map(|between| {
            let (voice, language) = bare.rsplit_once(between)?;
            Some((by_name(voice.trim())?, Some(Language::parse(language.trim())?)))
        })
    };
    one(names).or_else(|| names.split(',').find_map(one)).or_else(|| names.split_whitespace().find_map(one))
}

/// The speaking voice with the gender and age asked for (`<voice
/// gender="female" age="6">`) in a language, where the voice in use is not
/// like that. `None` where nothing is asked for, the voice in use has it, or
/// none does.
pub fn described(
    language: Language,
    now: &'static Voice,
    gender: Option<&str>,
    age: Option<&str>,
) -> Option<&'static Voice> {
    let gender = match gender.unwrap_or_default().trim().to_ascii_lowercase().as_str() {
        "male" => Some(Gender::Male),
        "female" => Some(Gender::Female),
        _ => None,
    };
    let age = match age.unwrap_or_default().trim().parse::<u32>() {
        Ok(0..=14) => Some(Age::Child),
        Ok(15..=59) => Some(Age::Adult),
        Ok(_) => Some(Age::Senior),
        Err(_) => None,
    };
    let fits = |voice: &Voice, gender: Option<Gender>, age: Option<Age>| {
        gender.is_none_or(|gender| voice.gender == gender) && age.is_none_or(|age| voice.age == age)
    };
    let first = |gender, age| {
        if fits(now, gender, age) {
            return Some(now);
        }
        // A singing preset sings: it is never what a text asks for so
        voices_for(language)
            .find(|voice| voice.speaker().is_none_or(|speaker| speaker.singing.is_none()) && fits(voice, gender, age))
    };
    let wanted = first(gender, age).or_else(|| first(gender, None))?;
    Some(wanted).filter(|voice| voice.id != now.id)
}

/// The default voice.
pub fn default_voice() -> &'static Voice {
    find(DEFAULT_VOICE_ID).unwrap_or(VOICES[0])
}

/// The voices that speak a language, in the order of [`VOICES`].
pub fn voices_for(language: Language) -> impl Iterator<Item = &'static Voice> {
    VOICES.iter().copied().filter(move |voice| voice.speaks(language))
}

/// The voice that speaks a language for a voice that does not speak it (a
/// recorded voice in Slovenian or Polish): the default voice, which speaks every
/// language.
pub fn stand_in(_language: Language) -> &'static Voice {
    default_voice()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn registry() {
        let ids: Vec<&str> = VOICES.iter().map(|voice| voice.id).collect();
        assert_eq!(
            ids,
            [
                "josip",
                "detence",
                "baba",
                "djedo",
                "zvonko",
                "stojan",
                "mirsad",
                "orguljas",
                "dalmacija_klapa",
                "trubac",
                "harmonikas",
                "sevdalija",
                "sazlija",
                "lika_velebit",
                "solunac",
                "sarajevo_bembasa",
                "becarac"
            ]
        );
        assert!(ids.iter().all(|id| id.is_ascii()));
        assert_eq!(default_voice().id, "zvonko");
        assert_eq!(find("djed").map(|voice| voice.display_name), Some("Đedo"));
        assert_eq!(find("pjevac").map(|voice| (voice.id, voice.base_voice_id)), Some(("lika_velebit", Some("zvonko"))));
        assert_eq!(find("baba").map(|voice| (voice.data_file(), voice.base_pitch)), Some((Some("Josip.bin"), 1.2)));
        assert_eq!(find("nobody"), None);
        assert_eq!((find("josip").unwrap().nominal_wpm(), find("zvonko").unwrap().nominal_wpm()), (186.0, 175.0));
        assert_eq!(find("vlado").map(|voice| voice.id), Some("josip"));
        let djedo = find("djedo").unwrap();
        assert_eq!(
            (djedo.base_voice_id, djedo.data_file(), djedo.base_pitch, djedo.language, djedo.age, djedo.gender),
            (Some("josip"), Some("Josip.bin"), 0.75, Language::Serbian, Age::Senior, Gender::Male)
        );
    }

    /// The maintainer's names of 2026-12-01.
    #[test]
    fn the_formant_voices_are_named_in_every_language() {
        use Language::*;
        let names = |id| Language::ALL.map(|language| find(id).unwrap().name_in(language).unwrap());
        assert_eq!(
            names("zvonko"),
            ["Zvonko", "Milorad", "Senad", "Boštjan", "Janusz", "Mateo", "Michael", "Michael", "Michael"]
        );
        assert_eq!(
            names("stojan"),
            ["Krešimir", "Stojan", "Enes", "Matjaž", "Franciszek", "Gabriel", "John", "John", "John"]
        );
        assert_eq!(
            names("mirsad"),
            ["Ante", "Aleksandar", "Mirsad", "Jernej", "Piotr", "Rafael", "Chris", "Chris", "Chris"]
        );
        for voice in VOICES {
            assert_eq!(voice.name_in(voice.language), Some(voice.display_name), "{}", voice.id);
            assert!(voice.speaks(voice.language), "{}", voice.id);
        }
        // The singing presets speak their four languages under one name.
        let klapa = find("dalmacija_klapa").unwrap();
        assert!(PRESET_LANGUAGES.iter().all(|&language| klapa.name_in(language) == Some("Dalmacija Klapa")));
        assert_eq!(klapa.name_in(Spanish), None);
        assert_eq!(find("trubac").unwrap().name_in(Croatian), Some("Trubač - Kreće se lađa francuska"));
    }

    #[test]
    fn the_recorded_voices_speak_croatian_serbian_and_bosnian() {
        use Language::*;
        for id in ["josip", "detence", "baba", "djedo"] {
            let voice = find(id).unwrap();
            assert_eq!(voice.languages().collect::<Vec<_>>(), [Croatian, Serbian, Bosnian], "{id}");
            assert_eq!(voice.name_in(Slovenian), None, "{id}");
            assert_eq!(voice.name_in(Polish), None, "{id}");
            assert_eq!(voice.name_in(Serbian), Some(voice.display_name), "{id}");
        }
        let counts = Language::ALL.map(|language| voices_for(language).count());
        // Spanish and English have the three formant voices alone: Mateo,
        // Gabriel, Rafael; Michael, John, Chris
        assert_eq!(counts, [17, 17, 17, 13, 13, 3, 3, 3, 3]);
        let spanish: Vec<_> = voices_for(Spanish).map(|voice| voice.id).collect();
        assert_eq!(spanish, ["zvonko", "stojan", "mirsad"]);
        assert!(voices_for(Slovenian).all(|voice| voice.is_formant()));
        assert!(voices_for(Polish).all(|voice| voice.is_formant()));
        for language in Language::ALL {
            assert!(stand_in(language).speaks(language));
            assert_eq!(stand_in(language).id, DEFAULT_VOICE_ID);
        }
    }

    /// A host may find a voice by any of its names, folded to ASCII in any
    /// case (Speech Dispatcher): no two voices share one.
    #[test]
    fn every_name_belongs_to_one_voice() {
        let fold = |name: &str| -> String {
            name.chars()
                .map(|c| match c {
                    'č' | 'ć' | 'Č' | 'Ć' => 'c',
                    'š' | 'Š' => 's',
                    'ž' | 'Ž' => 'z',
                    'đ' | 'Đ' => 'd',
                    c => c.to_ascii_lowercase(),
                })
                .collect()
        };
        let mut owners = std::collections::HashMap::new();
        for voice in VOICES {
            for language in voice.languages() {
                let name = fold(voice.name_in(language).unwrap());
                assert_eq!(*owners.entry(name.clone()).or_insert(voice.id), voice.id, "{name}");
            }
        }
    }
}
