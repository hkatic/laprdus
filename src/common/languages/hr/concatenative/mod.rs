//! The recorded voices: Josip and the voices derived from him. The
//! recordings are in `data/hr/Josip`. Vlado, the second recorded voice, was
//! removed on 2026-12-01 (the maintainer: his recordings were of poor
//! quality); a saved `vlado` is Josip (`voice::find()`).

use crate::language::Language;
use crate::voice::{Age, Gender, Voice};

/// The languages of the recorded voices (the maintainer's decision of
/// 2026-12-01): not Slovenian, where Zvonko speaks for them.
pub static LANGUAGES: [Language; 3] = [Language::Croatian, Language::Serbian, Language::Bosnian];

pub static JOSIP: Voice = Voice::recorded("josip", "Josip", Language::Croatian, &LANGUAGES, "Josip.bin", 186.0);
/// A child.
pub static DETENCE: Voice = JOSIP.derived("detence", "Detence", Gender::Male, Age::Child, 1.5);
/// A grandmother.
pub static BABA: Voice = JOSIP.derived("baba", "Baba", Gender::Female, Age::Senior, 1.2);
/// A grandfather; "djed" before version 2.0. Made of Vlado's recordings until
/// 2026-12-01, of Josip's since, with the same pitch of character; his
/// native language stays Serbian (the maintainer's decision).
pub static DJEDO: Voice =
    Voice { language: Language::Serbian, ..JOSIP.derived("djedo", "Đedo", Gender::Male, Age::Senior, 0.75) };
