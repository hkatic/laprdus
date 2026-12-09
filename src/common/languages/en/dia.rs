//! The notation of the English lexicon: one pronunciation for the three
//! accents.
//!
//! A form is written with the vowels as Wells's lexical sets (J. C. Wells,
//! Accents of English, 1982, vol. 1, ch. 2) and with r wherever a rhotic
//! accent has one; `mapping.rs` says what each accent makes of it. One ASCII
//! character a sound:
//!
//! ```text
//! I KIT      E DRESS    a TRAP     Q LOT      V STRUT    U FOOT     @ commA
//! i FLEECE   u GOOSE    A PALM     O THOUGHT  3 NURSE    y happY
//! e FACE     o GOAT     Y PRICE    W MOUTH    X CHOICE
//! B BATH     C CLOTH    7 NEAR     8 SQUARE   9 CURE
//! p b t d k g   c (tʃ)  J (dʒ)   f v T (θ) D (ð) s z S (ʃ) Z (ʒ) h
//! m n N (ŋ) l r j w
//! '  primary stress, before its vowel       %  secondary stress
//! ```
//!
//! START is `Ar`, NORTH and FORCE are `Or`, lettER is `@r`, NURSE is `3r`;
//! NEAR, SQUARE and CURE are followed by `r` where the spelling has one (near
//! `n'7r`, idea `Yd'7`). `tools/english/dia.py` is the same notation for the
//! tool that builds the table: change the two together.

pub(super) const PRIMARY: u8 = b'\'';
pub(super) const SECONDARY: u8 = b'%';
const VOWELS: &[u8] = b"IEaQVU@iuAO3yeoYWXBC789";
const CONSONANTS: &[u8] = b"pbtdkgcJfvTDszSZhmnNlrjw";

/// One sound of a form.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Dia {
    pub sym: u8,
    /// 1 primary, 2 secondary, 0 none (and every consonant).
    pub stress: u8,
}

impl Dia {
    pub(super) fn is_vowel(self) -> bool {
        is_vowel(self.sym)
    }
}

pub(super) fn is_vowel(sym: u8) -> bool {
    VOWELS.contains(&sym)
}

pub(super) fn is_consonant(sym: u8) -> bool {
    CONSONANTS.contains(&sym)
}

/// The sounds of a form; a character that is no sound of the notation is
/// left out.
pub(super) fn parse(form: &str) -> Vec<Dia> {
    let mut out = Vec::with_capacity(form.len());
    let mut stress = 0;
    for &c in form.as_bytes() {
        match c {
            PRIMARY => stress = 1,
            SECONDARY => stress = 2,
            c if is_vowel(c) => {
                out.push(Dia { sym: c, stress });
                stress = 0;
            }
            c if is_consonant(c) => out.push(Dia { sym: c, stress: 0 }),
            _ => {}
        }
    }
    out
}

/// Whether a text is a form of the notation with at least one vowel.
pub(super) fn is_form(form: &str) -> bool {
    let bytes = form.as_bytes();
    bytes.iter().all(|&c| c == PRIMARY || c == SECONDARY || is_vowel(c) || is_consonant(c))
        && bytes.iter().any(|&c| is_vowel(c))
}
