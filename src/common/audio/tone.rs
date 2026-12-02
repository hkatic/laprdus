//! Bass, midrange and treble: a low shelf at 200 Hz, a peak at 1 kHz (half
//! the gain at 500 Hz and 2 kHz) and a high shelf at 4 kHz on the whole output
//! of every voice, from -12 dB at 0 to +12 dB at 100 (the maintainer's
//! requests of 2026-12-01 and 2026-12-02). 50 leaves the sound exactly as it
//! is: no filter runs. The bands run before the volume boost and the limiter,
//! so a raised band is held under the ceiling by the true-peak limiter, not
//! clipped.

use super::boost::Section;
use crate::params::{
    BASS_SHELF_HZ, MID_BANDWIDTH_OCTAVES, MID_PEAK_HZ, TREBLE_SHELF_HZ, VOICE_QUALITY_DEFAULT, VOICE_QUALITY_MAX,
    VOICE_QUALITY_MIN, tone_db,
};

/// Shapes `wave` for a bass, a midrange and a treble setting of 0-100.
pub fn shape_tone(wave: &mut [f32], fs: u32, bass: i32, mid: i32, treble: i32) {
    let fs = fs as f32;
    let band = |value: i32, make: fn(f32, f32, f32) -> Section, freq: f32| {
        (value.clamp(VOICE_QUALITY_MIN, VOICE_QUALITY_MAX) != VOICE_QUALITY_DEFAULT)
            .then(|| make(freq, fs, tone_db(value)))
    };
    let peak: fn(f32, f32, f32) -> Section = |freq, fs, db| Section::peaking(freq, fs, db, MID_BANDWIDTH_OCTAVES);
    let mut sections: Vec<Section> = [
        band(bass, Section::low_shelf, BASS_SHELF_HZ),
        band(mid, peak, MID_PEAK_HZ),
        band(treble, Section::high_shelf, TREBLE_SHELF_HZ),
    ]
    .into_iter()
    .flatten()
    .collect();
    if sections.is_empty() {
        return;
    }
    for x in wave.iter_mut() {
        let silent = *x == 0.0;
        let mut y = f64::from(*x);
        for section in &mut sections {
            // A filter fed exact zeros stalls at the smallest numbers a
            // double holds, on which arithmetic is many times slower
            if silent {
                section.settle();
            }
            y = section.tick(y);
        }
        *x = y as f32;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The level of a sine of `freq` after the bands, in dB.
    fn gain_db(freq: f32, bass: i32, mid: i32, treble: i32) -> f64 {
        const FS: u32 = 22050;
        let n = FS as usize;
        let mut wave: Vec<f32> =
            (0..n).map(|i| (2.0 * std::f32::consts::PI * freq * i as f32 / FS as f32).sin() * 0.25).collect();
        let input: f64 = wave[n / 2..].iter().map(|&x| f64::from(x).powi(2)).sum();
        shape_tone(&mut wave, FS, bass, mid, treble);
        let output: f64 = wave[n / 2..].iter().map(|&x| f64::from(x).powi(2)).sum();
        10.0 * (output / input).log10()
    }

    #[test]
    fn fifty_leaves_the_sound_as_it_is() {
        let wave: Vec<f32> = (0..1000).map(|i| ((i * 37 % 101) as f32 - 50.0) / 60.0).collect();
        let mut shaped = wave.clone();
        shape_tone(&mut shaped, 22050, 50, 50, 50);
        assert!(shaped == wave);
        // Out of range values are the ends of the range
        assert!((gain_db(60.0, -10, 50, 50) - gain_db(60.0, 0, 50, 50)).abs() < 1e-9);
        assert!((gain_db(1000.0, 50, 140, 50) - gain_db(1000.0, 50, 100, 50)).abs() < 1e-9);
    }

    #[test]
    fn the_shelves_reach_twelve_decibels() {
        for (freq, bass, treble, expected) in [
            (40.0, 0, 50, -12.0),
            (40.0, 100, 50, 12.0),
            (40.0, 75, 50, 6.0),
            (9000.0, 50, 0, -12.0),
            (9000.0, 50, 100, 12.0),
            // Each leaves the other's band alone
            (40.0, 50, 100, 0.0),
            (9000.0, 100, 50, 0.0),
            (1000.0, 100, 100, 0.0),
        ] {
            let gain = gain_db(freq, bass, 50, treble);
            assert!((gain - expected).abs() < 1.0, "{freq} Hz, bass {bass}, treble {treble}: {gain:.2} dB");
        }
        // Half the gain at the corner
        assert!((gain_db(200.0, 100, 50, 50) - 6.0).abs() < 1.0);
        assert!((gain_db(4000.0, 50, 50, 100) - 6.0).abs() < 1.0);
    }

    #[test]
    fn the_midrange_peaks_at_one_kilohertz() {
        for (freq, mid, expected, tolerance) in [
            (1000.0, 0, -12.0, 0.1),
            (1000.0, 100, 12.0, 0.1),
            (1000.0, 75, 6.0, 0.1),
            // Half the gain at the edges of the band, two octaves apart
            (500.0, 100, 6.0, 0.5),
            (2000.0, 100, 6.0, 0.5),
            (500.0, 0, -6.0, 0.5),
            (2000.0, 0, -6.0, 0.5),
            // Little of it in the bass and the treble
            (60.0, 100, 0.0, 1.0),
            (9000.0, 100, 0.0, 1.5),
        ] {
            let gain = gain_db(freq, 50, mid, 50);
            assert!((gain - expected).abs() < tolerance, "{freq} Hz, midrange {mid}: {gain:.2} dB");
        }
    }

    #[test]
    fn silence_leaves_no_state_behind() {
        let mut wave = vec![0.5f32; 64];
        wave.extend(std::iter::repeat_n(0.0, 22050));
        shape_tone(&mut wave, 22050, 100, 0, 100);
        assert!(wave[wave.len() - 100..].iter().all(|&x| x == 0.0));
    }
}
