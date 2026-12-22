//! The realization of a language whose phones are its own: durations, acoustic
//! segments, transitions, levels and melody.
//!
//! [`ClauseBuilder`](super::builder::ClauseBuilder) holds the values of the
//! South Slavic languages next to its mathematics. A language that shares the
//! mathematics (targets, loci, dominance, smoothing, the synthesizer) but none
//! of the values implements [`Realization`], returns it from
//! `Rules::realization()` and sets `Utterance::realized_by`. The builder asks
//! it at each stage, and nothing of the other languages' path runs.

use super::phones::{NoiseSpec, Ph};
use crate::prosody::Utterance;
use crate::prosody::intonation::Syllable;

/// The part of a phone a segment is.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Part {
    #[default]
    Plain,
    /// Stop or affricate occlusion.
    Closure,
    /// Burst (stops) or friction (affricates).
    Release,
}

/// One acoustic segment as the realization describes it. Levels are those of
/// `Frame`; frequencies come from the phone's row, unless `f` gives them.
#[derive(Clone, Copy, Debug)]
pub struct Sound {
    pub ph: Ph,
    pub part: Part,
    pub ms: f32,
    /// Moves to the phone's own formants, where a segment without it only
    /// leads from its left neighbour to its right one.
    pub has_target: bool,
    /// Keeps its own formants up to the edge (nasals).
    pub abrupt: bool,
    pub av: f32,
    pub ah: f32,
    /// Friction with soft edges.
    pub af: f32,
    /// Friction with a sharp onset, and its time constant (0 = sustained).
    pub burst: f32,
    pub burst_decay: f32,
    /// Tilt of the source on top of the voice's own (dB at 3 kHz).
    pub tilt: f32,
    pub nasal: f32,
    /// Semitones.
    pub f0_shift: f32,
    /// Uses the phone's noise spectrum.
    pub noise: bool,
    /// Bandwidth of F1 where it is not the phone's own.
    pub b1: Option<f32>,
    /// The voicing left at the end of the segment, as a share of `av`.
    pub av_end: f32,
    /// F1 to F3 of the segment where they are not those of the phone's row:
    /// a language whose accents say one phone differently (the English
    /// vowels), and the parts of a diphthong.
    pub f: Option<[f32; 3]>,
    /// An antiresonance of the tract while the segment lasts, and the
    /// resonance that comes with it: the frequency and bandwidth of each
    /// (Hz). The closed mouth of a nasal is a side branch that takes the
    /// sound out near one frequency and adds a pole beside it, and where
    /// the two lie tells the nasals apart.
    pub zero: Option<[f32; 4]>,
    /// The spectrum of the segment's noise where it is not the phone's own
    /// (with `noise`): a burst that changes with the vowel after it.
    pub spectrum: Option<NoiseSpec>,
}

impl Sound {
    pub fn new(ph: Ph, part: Part, ms: f32) -> Self {
        Self {
            ph,
            part,
            ms,
            has_target: false,
            abrupt: false,
            av: 0.0,
            ah: 0.0,
            af: 0.0,
            burst: 0.0,
            burst_decay: 0.0,
            tilt: 0.0,
            nasal: 0.0,
            f0_shift: 0.0,
            noise: false,
            b1: None,
            av_end: 1.0,
            f: None,
            zero: None,
            spectrum: None,
        }
    }
}

/// Levels that are the same for the whole clause.
#[derive(Clone, Copy, Debug)]
pub struct Levels {
    /// The share of the level lost over the clause.
    pub decline: f32,
    /// The last syllable of a statement: its level and the tilt added.
    pub final_gain: f32,
    pub final_tilt: f32,
    /// How far the last sound before a pause fades over its second half.
    pub final_fade: f32,
    /// The first 6 ms of an affricate's friction over its body.
    pub affricate_attack: f32,
    /// The pitch after a voiceless consonant (semitones).
    pub voiceless_pitch: f32,
}

/// What a language says about its own phones.
pub trait Realization: Sync {
    /// The duration of every phone in ms at `speed`, the effective one.
    fn durations(&self, utt: &Utterance, speed: f32) -> Vec<f32>;

    /// The segments of phone `i`, which lasts `ms`.
    fn segments(&self, utt: &Utterance, i: usize, ms: f32, speed: f32, out: &mut Vec<Sound>);

    /// F2 and F3 of a consonant whose place follows the vowel (the velars), by
    /// that vowel's own F1 to F3; `None` for the loci of the phone's row.
    fn place(&self, ph: Ph, vowel: Option<[f32; 3]>) -> Option<[f32; 2]>;

    /// The phone whose sound colours consonant `i` (its place and the
    /// formants it moves to), where that is not the nearest full vowel after
    /// it: a glide it is released into, or the vowel before a consonant that
    /// closes a syllable. `None` keeps the nearest full vowel.
    fn context(&self, _utt: &Utterance, _i: usize) -> Option<usize> {
        None
    }

    /// After the release of a stop: how far F1 is open at the edge, and the ms
    /// it takes for the rest.
    fn opening(&self, ph: Ph) -> (f32, f32);

    fn levels(&self) -> Levels;

    /// Whether the closure of a stop right after a vowel takes its place from
    /// that vowel, whatever `context()` names.
    fn closes_from_the_vowel(&self) -> bool {
        false
    }

    /// Whether the voice dips where a word that begins with a vowel follows
    /// one that ends in a vowel, as it does in a language without a
    /// realization of its own.
    fn parts_vowels_of_words(&self) -> bool {
        false
    }

    /// How slowly the pitch follows the points of `melody()` (ms), at `speed`.
    fn smoothing_ms(&self, _speed: f32) -> f32 {
        16.0
    }

    /// The melody: points of (ms, semitones around the voice's pitch) in
    /// rising time, joined by straight lines and then smoothed.
    fn melody(&self, utt: &Utterance, syllables: &[Syllable], total_ms: f32, speed: f32) -> Vec<(f32, f32)>;
}
