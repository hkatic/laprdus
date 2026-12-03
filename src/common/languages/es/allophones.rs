//! The sounds of a breath group as they are said next to one another, across
//! words as within them.
//!
//! Sources: H. Avelino, "Mexico City Spanish", Journal of the IPA,
//! doi:10.1017/S0025100316000232 (b, d, g; the nasals; y); RAE/ASALE,
//! *Ortografía de la lengua española* I.2, "Sonidos y fonemas" (cambio with a
//! closed b, loba with an open one).

use super::phonemize::Sound;
use super::syllables::Role;
use crate::formant::phones::Ph;

/// A sound and what it is in its syllable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Said {
    pub(super) sound: Sound,
    pub(super) role: Role,
}

impl Said {
    fn is_nasal(self) -> bool {
        matches!(self.sound, Sound::M | Sound::N | Sound::Ny)
    }
}

/// The phone of a sound between its neighbours; `None` for a pause.
pub(super) fn phone(previous: Option<Said>, this: Said, next: Option<Said>) -> Ph {
    // After a pause or a nasal b, d, g and y are closed, d and y after l too;
    // everywhere else they are approximants.
    let after_pause_or_nasal = previous.is_none_or(Said::is_nasal);
    let closed = after_pause_or_nasal || previous.is_some_and(|previous| previous.sound == Sound::L);
    match (this.sound, this.role) {
        (Sound::A, _) => Ph::EsA,
        (Sound::E, _) => Ph::EsE,
        (Sound::O, _) => Ph::EsO,
        (Sound::I, Role::Nucleus) => Ph::EsI,
        (Sound::I, _) => Ph::EsJ,
        (Sound::U, Role::Nucleus) => Ph::EsU,
        (Sound::U | Sound::W, _) => Ph::EsW,
        (Sound::P, _) => Ph::EsP,
        (Sound::T, _) => Ph::EsT,
        (Sound::K, _) => Ph::EsK,
        (Sound::B, _) => {
            if after_pause_or_nasal {
                Ph::EsB
            } else {
                Ph::EsBh
            }
        }
        (Sound::D, _) => {
            if closed {
                Ph::EsD
            } else {
                Ph::EsDh
            }
        }
        (Sound::G, _) => {
            if after_pause_or_nasal {
                Ph::EsG
            } else {
                Ph::EsGh
            }
        }
        (Sound::Ye, _) => {
            if closed {
                Ph::EsYeStop
            } else {
                Ph::EsYe
            }
        }
        (Sound::Ch, _) => Ph::EsCh,
        (Sound::F, _) => Ph::EsF,
        (Sound::S, _) => Ph::EsS,
        (Sound::X, _) => Ph::EsX,
        (Sound::Ny, _) => Ph::EsNy,
        (Sound::L, _) => Ph::EsL,
        (Sound::Tap, _) => Ph::EsTap,
        (Sound::Trill, _) => Ph::EsTrill,
        // A nasal takes the place of the consonant after it: un vaso [um
        // baso], un gato [uŋ gato], within a word and across words. m keeps
        // its place before anything but a labial (himno, álbum).
        (Sound::M | Sound::N, _) => {
            let next = next.filter(|next| !next.sound.is_vowel()).map(|next| next.sound);
            match (this.sound, next) {
                (_, Some(Sound::P | Sound::B | Sound::M)) => Ph::EsM,
                (_, Some(Sound::F)) => Ph::EsMf,
                (Sound::M, _) => Ph::EsM,
                (_, Some(Sound::T | Sound::D)) => Ph::EsNt,
                (_, Some(Sound::Ch | Sound::Ye | Sound::Ny)) => Ph::EsNj,
                (_, Some(Sound::K | Sound::G | Sound::X | Sound::W)) => Ph::EsNg,
                // Alveolar at the end of a phrase, the profile's choice; much
                // of the Caribbean, Panama too, has [ŋ] there
                // (docs/spanish.md, regional differences).
                _ => Ph::EsN,
            }
        }
    }
}
