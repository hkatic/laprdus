//! Voice parameters: rate, pitch, volume, pauses, spelling and the four voice
//! quality settings, with their limits and the curves that turn a 0-100
//! setting into what the synthesizers use.

// Limits of the user-controlled speech rate and pitch. The recorded
// (concatenative) voices are rendered by PSOLA from their pitch marks and keep
// the narrower ranges (beyond them the periods thin out or pile up); the
// formant voices apply rate and pitch at the source and accept the wider ones.
// `VoiceParams::clamp()` enforces the wide limits; the concatenative planner
// narrows them again for itself.
pub const CONCAT_SPEED_MIN: f32 = 0.5;
pub const CONCAT_SPEED_MAX: f32 = 4.0; // 4.0x for NVDA rate boost
pub const CONCAT_USER_PITCH_MIN: f32 = 0.5;
pub const CONCAT_USER_PITCH_MAX: f32 = 2.0;
pub const FORMANT_SPEED_MIN: f32 = 0.25;
pub const FORMANT_SPEED_MAX: f32 = 4.0; // before acceleration
pub const FORMANT_USER_PITCH_MIN: f32 = 0.25;
pub const FORMANT_USER_PITCH_MAX: f32 = 4.0;

/// Acceleration multiplies the speech rate of every voice, so the same rate
/// slider reaches a higher (or lower) top speed. 1.0 leaves the rate alone.
pub const ACCELERATION_MIN: f32 = 0.5;
pub const ACCELERATION_MAX: f32 = 3.0;
pub const ACCELERATION_DEFAULT: f32 = 1.0;
/// Fastest rate the formant synthesizer renders (speed × acceleration); the
/// recorded voices stop at [`CONCAT_SPEED_MAX`].
pub const FORMANT_EFFECTIVE_SPEED_MAX: f32 = 8.0;

/// Words per minute of the formant voices at speed 1.0 and acceleration 1.0,
/// measured on running Croatian text with Zvonko (the other voices differ by
/// their tempo). Used to show rate limits in words per minute.
pub const FORMANT_NOMINAL_WPM: f32 = 175.0;

/// Inflection level of every voice: 0.0 is a monotone, 0.5 the measured pitch
/// movements, 1.0 twice those movements.
pub const INFLECTION_LEVEL_DEFAULT: f32 = 0.5;

/// How numbers are read.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum NumberMode {
    /// "123" → "sto dvadeset tri".
    #[default]
    WholeNumbers,
    /// "123" → "jedan dva tri".
    DigitByDigit,
}

/// Pause lengths in milliseconds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PauseSettings {
    /// After sentence-ending punctuation (. ! ?).
    pub sentence_pause_ms: u32,
    pub comma_pause_ms: u32,
    pub newline_pause_ms: u32,
    /// Between spelled characters.
    pub spelling_pause_ms: u32,
    /// Between the words of a clause; 0, the default, adds none.
    pub word_pause_ms: u32,
}

impl Default for PauseSettings {
    fn default() -> Self {
        Self {
            sentence_pause_ms: 100,
            comma_pause_ms: 100,
            newline_pause_ms: 100,
            spelling_pause_ms: 200,
            word_pause_ms: 0,
        }
    }
}

impl PauseSettings {
    pub const MAX_MS: u32 = 2000;

    pub fn clamp(&mut self) {
        for pause in [
            &mut self.sentence_pause_ms,
            &mut self.comma_pause_ms,
            &mut self.newline_pause_ms,
            &mut self.spelling_pause_ms,
            &mut self.word_pause_ms,
        ] {
            *pause = (*pause).min(Self::MAX_MS);
        }
    }
}

/// How a letter is read when text is spelled (screen reader character
/// navigation, typing echo, SAPI5 spell-out).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum SpellingMode {
    /// "b" → "be", "h" → "ha", "j" → "je".
    LetterNames,
    /// "b" → the sound [b], "f" → [f], "h" → [x]; q, w, x, y by name.
    #[default]
    LetterSounds,
}

// Spelling speed controls the silence after each character, never its speech
// rate. 100 adds no extra silence; 50 (the default) adds about 0.41 times the
// character's duration; 20 about 0.74 times; 0 adds its whole duration, plus
// the spelling pause.
pub const SPELLING_SPEED_MIN: i32 = 0;
pub const SPELLING_SPEED_MAX: i32 = 100;
pub const SPELLING_SPEED_DEFAULT: i32 = 50;

/// Spelling cadence factor, used for pauses only, never to scale speech:
/// 2^((s − 100) / 100), 0.5 at 0, 0.57 at 20, 0.71 at 50, 1.0 at 100. The
/// silence added is duration × (1/factor − 1).
pub fn spelling_rate_factor(spelling_speed: i32) -> f32 {
    let s = spelling_speed.clamp(SPELLING_SPEED_MIN, SPELLING_SPEED_MAX);
    crate::math::pow2f((s as f32 - 100.0) / 100.0)
}

// Volume boost (`VoiceParams::volume_boost`): 0-100 like the voice quality
// settings since 2026-12-31 (a switch until then; the maintainer's request, so
// that a listener finds the level that suits them, distorted or not). 50 is the
// plain output, sample for sample; VOLUME_BOOST_CLEAN is the switch as it was,
// the loudest speech without distortion. `audio::boost` drives the clause
// there with VOLUME_BOOST_GAIN (+14 dB), for a phone's earpiece in traffic, and
// holds the peaks under VOLUME_BOOST_CEILING with a lookahead peak limiter
// whose gain moves only between syllables, so nothing is waveshaped. The soft
// clipper above VOLUME_BOOST_KNEE is a safety net that the ceiling keeps idle.
pub const VOLUME_BOOST_DEFAULT: i32 = 50;
pub const VOLUME_BOOST_CLEAN: i32 = 75;
/// How much quieter the plain output is at 0.
pub const VOLUME_BOOST_CUT_DB: f32 = 12.0;
/// How much harder than at `VOLUME_BOOST_CLEAN` the clause is driven at 100.
/// The limiter lets the peaks through there and the soft clipper takes them:
/// no other way is left to get louder. 6 dB more would add 1 dB of level and
/// nothing but distortion besides.
pub const VOLUME_BOOST_OVERDRIVE_DB: f32 = 12.0;
/// Where the soft clipper starts at 100.
pub const VOLUME_BOOST_OVERDRIVE_KNEE: f32 = 0.5;
pub const VOLUME_BOOST_GAIN: f32 = 5.0;
/// On the true peak (the limiter also looks between the samples): the phone
/// resamples 22.05 to 48 kHz, and 0.944 keeps every voice under full scale
/// between the samples.
pub const VOLUME_BOOST_CEILING: f32 = 0.944;
pub const VOLUME_BOOST_KNEE: f32 = 0.9;
/// In boost mode the gain may rise at most this far above the gain of the
/// loudest syllable of the last 0.6 s, so the consonants keep their distance
/// from the vowels (6 for a day in November 2026: the bursts still came 4 dB
/// closer to the vowels).
pub const VOLUME_BOOST_MAX_LIFT_DB: f32 = 2.0;
pub const VOLUME_BOOST_TREBLE_DB: f32 = -3.0;
pub const VOLUME_BOOST_TREBLE_HZ: f32 = 4000.0;
// The hiss limiter of boost mode: while the band above VOLUME_BOOST_HISS_HZ
// dominates the sound (a sibilant, not a vowel), the part above
// VOLUME_BOOST_HISS_SPLIT_HZ is held VOLUME_BOOST_HISS_DB under the loudest
// nearby vowel, cut by at most VOLUME_BOOST_HISS_MAX_CUT_DB.
pub const VOLUME_BOOST_HISS_DB: f32 = -22.0;
pub const VOLUME_BOOST_HISS_HZ: f32 = 3000.0;
pub const VOLUME_BOOST_HISS_SPLIT_HZ: f32 = 2000.0;
pub const VOLUME_BOOST_HISS_MAX_CUT_DB: f32 = 24.0;
/// The same limiter on the plain output of the recorded voices, with a mild
/// hold: in the recordings the sibilants and f stand level with the vowels
/// ("The hiss where the ear is sharpest" in docs/formant.md). It acts on the
/// spans of those sounds alone (`limit_hiss_in()`). -10 dB until 2026-11-17,
/// when listeners found the recorded voices hard to understand and a phoneme
/// recognizer heard the sibilants right more often the less they were held
/// (98 of 208 trials at -10 dB, 105 at -7, 108 at -4, 111 unheld; "Clarity"
/// in docs/concatenative.md). 0 turns it off.
pub const RECORDED_HISS_DB: f32 = -4.0;

// Voice quality (head size, breathiness, roughness, brightness): four
// settings of 0-100 after the voice-parameter model of a classic formant
// synthesizer. 50 is the voice as its tables define it, so the defaults change
// nothing. See "Voice quality settings" in docs/formant.md.
pub const VOICE_QUALITY_MIN: i32 = 0;
pub const VOICE_QUALITY_MAX: i32 = 100;
pub const VOICE_QUALITY_DEFAULT: i32 = 50;
/// Formant factor at 100 (and its inverse at 0): a giant at 0 and a child at
/// 100; 1.25 until a listener found the steps hard to hear (November 2026).
pub const HEAD_SIZE_SPAN: f32 = 1.4;
/// Source emphasis at brightness 100.
pub const BRIGHTNESS_MAX_EMPHASIS: f32 = 0.85;
/// Source emphasis a fully tense voice (breathiness 0) reaches: a pressed
/// voice has stronger upper harmonics.
pub const BREATHINESS_TENSE_EMPHASIS: f32 = 0.88;
/// Share of the low shelf on the voicing a fully tense voice gives up: a
/// pressed voice has a weak fundamental.
pub const BREATHINESS_TENSE_BASS_CUT: f32 = 0.8;
// Brightness tilt: the top above BRIGHTNESS_SHARP_HZ is multiplied by up to
// BRIGHTNESS_SHARP_GAIN at 100; below 50 the pivot of the fold moves down to
// BRIGHTNESS_DULL_HZ at 0.
pub const BRIGHTNESS_SHARP_HZ: f32 = 1500.0;
pub const BRIGHTNESS_SHARP_GAIN: f32 = 3.0;
pub const BRIGHTNESS_DULL_HZ: f32 = 800.0;

// Bass, midrange and treble (the maintainer's requests of 2026-12-01 and
// 2026-12-02): 0-100 like the voice quality settings, 50 leaves the sound
// exactly as it is; a low shelf at BASS_SHELF_HZ, a peak at MID_PEAK_HZ and a
// high shelf at TREBLE_SHELF_HZ (the Audio EQ Cookbook's; the shelves with the
// slope 1, half the gain at the corner; the peak MID_BANDWIDTH_OCTAVES wide,
// half the gain at 500 Hz and 2 kHz) from -TONE_SHELF_DB at 0 to
// +TONE_SHELF_DB at 100, on the whole output of every voice
// (`audio::tone::shape_tone`). 1 kHz lies geometrically between the corners of
// the two shelves.
pub const BASS_SHELF_HZ: f32 = 200.0;
pub const MID_PEAK_HZ: f32 = 1000.0;
pub const MID_BANDWIDTH_OCTAVES: f32 = 2.0;
pub const TREBLE_SHELF_HZ: f32 = 4000.0;
pub const TONE_SHELF_DB: f32 = 12.0;

/// The gain of a bass, midrange or treble setting in dB: -12 at 0, 0 at 50,
/// +12 at 100.
pub fn tone_db(value: i32) -> f32 {
    (quality(value) - VOICE_QUALITY_DEFAULT) as f32 / (VOICE_QUALITY_MAX - VOICE_QUALITY_DEFAULT) as f32 * TONE_SHELF_DB
}

/// The gain of the plain output at a volume boost under 50: -12 dB at 0, and
/// exactly 1 from 50 up, where `audio::boost::Boost::at` takes over.
pub fn volume_boost_cut(value: i32) -> f32 {
    let below = (VOLUME_BOOST_DEFAULT - quality(value)).max(0) as f32 / VOLUME_BOOST_DEFAULT as f32;
    if below > 0.0 { crate::math::pow10f(-VOLUME_BOOST_CUT_DB * below / 20.0) } else { 1.0 }
}

fn quality(value: i32) -> i32 {
    value.clamp(VOICE_QUALITY_MIN, VOICE_QUALITY_MAX)
}

// The slider scale (the maintainer's request of 2026-12-02): every slider of a
// settings screen is a position of 0-100 %, shown and announced as such, and a
// multiplier setting (rate, pitch, acceleration) is 1.0 at 50 %, its lowest at
// 0 % and its highest at 100 %. The scale is geometric on each half, so equal
// steps are equal ratios (0.25-4.0: x1.149 a step of 5 %). The settings are
// stored as multipliers; only the screens use positions. Mirrored by
// `SettingFormat` on Android and `VoiceCatalog.sliderValue()` on Apple: change
// them together.
pub const SLIDER_MIDDLE: f32 = 50.0;
pub const SLIDER_MAX: f32 = 100.0;

/// The multiplier at a slider position of 0-100, for a range `min`-`max`
/// around 1.0 (`min` < 1 < `max`): `min` at 0, 1.0 at 50, `max` at 100.
pub fn slider_value(position: f32, min: f32, max: f32) -> f32 {
    let p = if position.is_finite() { position.clamp(0.0, SLIDER_MAX) } else { SLIDER_MIDDLE };
    let value = if p < SLIDER_MIDDLE {
        min.powf((SLIDER_MIDDLE - p) / SLIDER_MIDDLE)
    } else {
        max.powf((p - SLIDER_MIDDLE) / SLIDER_MIDDLE)
    };
    value.clamp(min, max)
}

/// The slider position of 0-100 of a multiplier, the inverse of
/// [`slider_value`].
pub fn slider_position(value: f32, min: f32, max: f32) -> f32 {
    if !value.is_finite() {
        return SLIDER_MIDDLE;
    }
    let value = value.clamp(min, max);
    let p = if value < 1.0 {
        SLIDER_MIDDLE - SLIDER_MIDDLE * value.ln() / min.ln()
    } else {
        SLIDER_MIDDLE + SLIDER_MIDDLE * value.ln() / max.ln()
    };
    p.clamp(0.0, SLIDER_MAX)
}

/// Factor every formant frequency is multiplied by for a head size setting:
/// 0.71 at 0 (a tract 40 % longer, a deeper voice), 1 at 50, 1.4 at 100 (30 %
/// shorter, a higher voice). The maintainer asked for the higher value to be
/// the higher voice; synthesizer A's head size runs the other way.
pub fn head_size_factor(head_size: i32) -> f32 {
    HEAD_SIZE_SPAN.powf((quality(head_size) as f32 - 50.0) / 50.0)
}

/// Diplophonia share for a roughness setting: 0 up to 50, 1 at 100, and the
/// square root of the distance from 50 in between, so that the rasp is heard
/// from the first steps above 50.
pub fn roughness_diplophonia(roughness: i32) -> f32 {
    let v = quality(roughness);
    if v <= 50 { 0.0 } else { ((v - 50) as f32 / 50.0).sqrt() }
}

/// Whisper share for a breathiness setting: 0 up to 50, 1 at 100.
pub fn breathiness_whisper(breathiness: i32) -> f32 {
    let v = quality(breathiness);
    if v <= 50 { 0.0 } else { (v - 50) as f32 / 50.0 }
}

/// Tension share for a breathiness setting: 0 from 50 up, 1 at 0: a pressed,
/// clear voice.
pub fn breathiness_tension(breathiness: i32) -> f32 {
    let v = quality(breathiness);
    if v >= 50 { 0.0 } else { (50 - v) as f32 / 50.0 }
}

/// Factor the voice's own breath noise is multiplied by for a breathiness
/// setting: 0 at 0, 1 from 50 up (above 50 the whisper adds the breath).
pub fn breathiness_noise_scale(breathiness: i32) -> f32 {
    let v = quality(breathiness);
    if v >= 50 { 1.0 } else { v as f32 / 50.0 }
}

/// Factor a voice's own jitter or shimmer is multiplied by: 0 at 0, 1 at 50,
/// 5 at 100.
pub fn voice_quality_scale(value: i32) -> f32 {
    let v = quality(value);
    if v <= 50 { v as f32 / 50.0 } else { 1.0 + (v - 50) as f32 / 50.0 * 4.0 }
}

/// Source emphasis for a brightness setting around a voice's own `base`.
pub fn brightness_emphasis(brightness: i32, base: f32) -> f32 {
    let v = quality(brightness);
    if v <= 50 { base * v as f32 / 50.0 } else { base + (BRIGHTNESS_MAX_EMPHASIS - base) * (v - 50) as f32 / 50.0 }
}

/// Everything a host can set about how a voice speaks. Both kinds of voices
/// apply rate, pitch and volume at the source.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VoiceParams {
    /// Speech rate (0.5 - 4.0; formant voices 0.25 - 4.0).
    pub speed: f32,
    /// Voice character pitch (0.25 - 4.0).
    pub pitch: f32,
    /// User pitch preference (0.5 - 2.0; formant voices 0.25 - 4.0).
    pub user_pitch: f32,
    /// Volume (0.0 - 1.0).
    pub volume: f32,
    /// Louder or quieter output, 0-100: 50 as it is, 75 as loud as it gets
    /// without distortion, 100 the loudest, which distorts.
    pub volume_boost: i32,
    /// Size of the pitch movements (0.0 - 1.0).
    pub inflection_level: f32,
    /// Rate multiplier (0.5 - 3.0).
    pub acceleration: f32,
    /// Emoji to text conversion (off by default).
    pub emoji_enabled: bool,
    /// Voice tags in the text, written with a backquote (`` `vs75 ``; off by
    /// default): `crate::markup::tags`.
    pub voice_tags: bool,
    pub number_mode: NumberMode,
    pub pause_settings: PauseSettings,
    pub spelling_mode: SpellingMode,
    /// Spelling cadence (0-100); lower adds more silence.
    pub spelling_speed: i32,
    /// Vocal tract length, 0-100.
    pub head_size: i32,
    /// Breath, 0-100: 0 a tense voice, 100 a whisper.
    pub breathiness: i32,
    /// Jitter and shimmer, 0-100.
    pub roughness: i32,
    /// Tone, 0-100.
    pub brightness: i32,
    /// Low frequencies, 0-100: a shelf below 200 Hz from -12 to +12 dB.
    pub bass: i32,
    /// Middle frequencies, 0-100: a peak at 1 kHz (500 Hz to 2 kHz) from -12
    /// to +12 dB.
    pub mid: i32,
    /// High frequencies, 0-100: a shelf above 4 kHz from -12 to +12 dB.
    pub treble: i32,
}

impl Default for VoiceParams {
    fn default() -> Self {
        Self {
            speed: 1.0,
            pitch: 1.0,
            user_pitch: 1.0,
            volume: 1.0,
            volume_boost: VOLUME_BOOST_DEFAULT,
            inflection_level: INFLECTION_LEVEL_DEFAULT,
            acceleration: ACCELERATION_DEFAULT,
            emoji_enabled: false,
            voice_tags: false,
            number_mode: NumberMode::default(),
            pause_settings: PauseSettings::default(),
            spelling_mode: SpellingMode::default(),
            spelling_speed: SPELLING_SPEED_DEFAULT,
            head_size: VOICE_QUALITY_DEFAULT,
            breathiness: VOICE_QUALITY_DEFAULT,
            roughness: VOICE_QUALITY_DEFAULT,
            brightness: VOICE_QUALITY_DEFAULT,
            bass: VOICE_QUALITY_DEFAULT,
            mid: VOICE_QUALITY_DEFAULT,
            treble: VOICE_QUALITY_DEFAULT,
        }
    }
}

impl VoiceParams {
    /// Brings every value into its range. A NaN or infinite rate or pitch
    /// would reach the durations and filters of the formant voices, so those
    /// go back to their defaults.
    pub fn clamp(&mut self) {
        let finite = |value: f32, default: f32, min: f32, max: f32| {
            if value.is_finite() { value.clamp(min, max) } else { default }
        };
        self.speed = finite(self.speed, 1.0, FORMANT_SPEED_MIN, FORMANT_SPEED_MAX);
        self.pitch = finite(self.pitch, 1.0, 0.25, 4.0);
        self.user_pitch = finite(self.user_pitch, 1.0, FORMANT_USER_PITCH_MIN, FORMANT_USER_PITCH_MAX);
        self.volume = finite(self.volume, 1.0, 0.0, 1.0);
        self.inflection_level = finite(self.inflection_level, INFLECTION_LEVEL_DEFAULT, 0.0, 1.0);
        self.acceleration = finite(self.acceleration, ACCELERATION_DEFAULT, ACCELERATION_MIN, ACCELERATION_MAX);
        self.spelling_speed = self.spelling_speed.clamp(SPELLING_SPEED_MIN, SPELLING_SPEED_MAX);
        for value in [
            &mut self.volume_boost,
            &mut self.head_size,
            &mut self.breathiness,
            &mut self.roughness,
            &mut self.brightness,
            &mut self.bass,
            &mut self.mid,
            &mut self.treble,
        ] {
            *value = quality(*value);
        }
        self.pause_settings.clamp();
    }

    /// Speech rate the voices actually render: speed times acceleration. The
    /// recorded voices narrow it to their own range ([`CONCAT_SPEED_MAX`]).
    pub fn effective_speed(&self) -> f32 {
        let s = self.speed * self.acceleration;
        if s.is_finite() { s.clamp(FORMANT_SPEED_MIN, FORMANT_EFFECTIVE_SPEED_MAX) } else { 1.0 }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slider_scale_has_its_ends_and_its_middle() {
        for (min, max) in [(FORMANT_SPEED_MIN, FORMANT_SPEED_MAX), (0.5, 2.0), (ACCELERATION_MIN, ACCELERATION_MAX)] {
            assert_eq!(slider_value(0.0, min, max), min);
            assert_eq!(slider_value(50.0, min, max), 1.0);
            assert!((slider_value(100.0, min, max) - max).abs() < 1e-6);
            assert_eq!(slider_position(min, min, max), 0.0);
            assert_eq!(slider_position(1.0, min, max), 50.0);
            assert!((slider_position(max, min, max) - 100.0).abs() < 1e-4);
            // Out of range and non-finite values
            assert_eq!(slider_value(-5.0, min, max), min);
            assert!((slider_value(150.0, min, max) - max).abs() < 1e-6);
            assert_eq!(slider_value(f32::NAN, min, max), 1.0);
            assert_eq!(slider_position(f32::NAN, min, max), 50.0);
            assert_eq!(slider_position(0.01, min, max), 0.0);
            assert!((slider_position(9.0, min, max) - 100.0).abs() < 1e-4);
            // Every position of 5 % comes back as itself
            for step in 0..=20 {
                let position = step as f32 * 5.0;
                let back = slider_position(slider_value(position, min, max), min, max);
                assert!((back - position).abs() < 1e-3, "{min}-{max}: {position} came back as {back}");
            }
        }
    }

    #[test]
    fn the_slider_scale_is_geometric() {
        // 0.25-4.0: 2.0 is three quarters, 0.5 a quarter; a 5 % step is x1.149
        assert!((slider_value(75.0, 0.25, 4.0) - 2.0).abs() < 1e-5);
        assert!((slider_value(25.0, 0.25, 4.0) - 0.5).abs() < 1e-6);
        assert!((slider_value(55.0, 0.25, 4.0) - 1.148_698).abs() < 1e-5);
        assert!((slider_position(1.5, 0.25, 4.0) - 64.624).abs() < 1e-2);
        // 0.5-3.0, uneven: each half has its own ratio
        assert!((slider_value(25.0, 0.5, 3.0) - 0.5f32.sqrt()).abs() < 1e-6);
        assert!((slider_value(75.0, 0.5, 3.0) - 3.0f32.sqrt()).abs() < 1e-5);
    }
}
