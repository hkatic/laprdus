//! Laprdus: a Croatian, Serbian, Bosnian and Slovenian text-to-speech engine.
//!
//! * [`formant`] and `concatenative` hold the two kinds of synthesis,
//! * `languages` one module per language: adding a language is adding a
//!   folder there and one line to its list.

pub mod audio;
pub mod concatenative;
pub mod config;
pub mod dictionary;
pub mod engine;
pub mod formant;
pub mod language;
pub mod languages;
pub mod markup;
mod math;
pub mod params;
pub mod prosody;
pub mod text;
pub mod voice;

/// Sample rate of all audio the engine produces (Hz, 16-bit mono).
pub const SAMPLE_RATE: u32 = 22050;

/// How many samples a duration has. Counted in 64 bits: in 32, as until
/// 2026-12-24, the product runs over at 194.8 seconds, and 200 seconds are
/// five.
pub fn samples_in(duration_ms: u32) -> usize {
    usize::try_from(u64::from(SAMPLE_RATE) * u64::from(duration_ms) / 1000).unwrap_or(usize::MAX)
}

/// Silence as long as a pause.
pub fn silence(duration_ms: u32) -> impl Iterator<Item = i16> {
    std::iter::repeat_n(0, samples_in(duration_ms))
}

#[cfg(test)]
mod tests {
    use super::{samples_in, silence};

    #[test]
    fn a_long_silence_has_its_whole_length() {
        for (ms, samples) in [(0, 0), (1, 22), (10_000, 220_500), (194_783, 4_294_965), (194_784, 4_294_987)] {
            assert_eq!((samples_in(ms), silence(ms).count()), (samples, samples), "{ms} ms");
        }
        assert_eq!(samples_in(200_000), 200 * 22_050);
        // As much as the platform can count
        assert!(samples_in(u32::MAX) as u64 >= u64::from(u32::MAX));
    }
}
