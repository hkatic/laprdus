//! The boundary movements of the Polish melody ("The end of a Polish statement
//! and the wh-question" in 4b of `docs/formant.md`).
//!
//! The intonation model draws the movements of read Croatian
//! (`prosody/intonation.rs`); Polish keeps its accents and its sentence start
//! and sets these:
//!
//! - **The fall that ends a statement** is the size Polish speakers make.
//!   With the Croatian 4.5 semitones the voice fell to the bottom of the
//!   range in the stressed syllable of the last word (Polish stresses the
//!   one before the last) and stayed there for the rest of it: a statement
//!   ended 5.9 semitones under its median and lay level at the bottom for
//!   145 ms, a word said alone fell 9-10 semitones to 81-85 Hz (Janusz).
//!   The 129 sentences of the Polish dev set of Google's FLEURS (CC BY 4.0),
//!   read by Polish men (243 recordings), end 2.0 semitones under their
//!   median (the middle half -2.9 to -0.9), 3.4 under the highest point of
//!   their last 600 ms, after a gradual descent over their last half second,
//!   and stay level at the end for 45 ms; Olaf of Lingua Libre falls 3-6
//!   semitones over lato, rzeka, ulica said alone and ends near his median.
//!   Grabe and Karpiński 2003 (15th ICPhS, Table 1; six speakers of
//!   standard Polish): 79 % of Polish declaratives end in ML, the nuclear
//!   syllable lower than a high before it and followed by a low, 10 % in HL.
//! - **An exclamation** falls by the same share of the Croatian value; no
//!   Polish measurement of exclamations was at hand, so the value is
//!   provisional.
//! - **A question with a question word falls** at its end, as a statement
//!   does: Grabe and Karpiński, Table 1, wh-questions 50 % ML, 38.9 % LH,
//!   5.6 % LL and MH. Two of their six speakers always rose; the rise is the
//!   variant left for the Polish tester. A question word said alone (Co?)
//!   keeps the rise: their wh-questions were sentences. A yes/no question rises, with czy
//!   or without (their Table 1: with czy 66.7 % LH and 27.8 % MH, without
//!   94.4 % LH; Żygis, Pape, Jesus and Jaskuła 2014, Speech Prosody 7, 16
//!   speakers: the last vowel of a polar question without czy rises by
//!   81 Hz in men, a statement's falls by 17), as the model has it.

use crate::prosody::Melody;

/// The fall that ends a Polish statement, in semitones under the level. With
/// 1.0 the FLEURS sentences read by Janusz end 2.4 semitones under his
/// median, the Polish men's 2.0 under theirs; 0.5 ends at 1.9 but leaves
/// less of the movement that makes a statement sound finished, 1.5 and 2.0
/// end at 2.9 and 3.4 (the listening set has the four).
const STATEMENT_FALL: f32 = 1.0;

/// The Polish melody's boundary movements.
pub const MELODY: Melody = Melody {
    statement_fall: STATEMENT_FALL,
    exclamation_fall: STATEMENT_FALL * Melody::SHARED.exclamation_fall / Melody::SHARED.statement_fall,
    wh_question_rises: false,
};
