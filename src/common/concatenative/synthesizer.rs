//! Clause synthesis with a recorded voice.
//!
//! The recordings are analysed (pitch marks, voicing, sounding part) before
//! the first synthesis, and again before the first one after the voice
//! character pitch or the head size has changed, because those warp the
//! spectrum of the recordings.

use super::prosody::plan_clause;
use super::psola::render;
use super::unit_bank::UnitBank;
use super::voice_data::VoiceData;
use crate::audio::boost::{Boost, boost_volume, boost_volume_in, limit_hiss_in};
use crate::audio::brightness::tilt_brightness;
use crate::audio::tone::shape_tone;
use crate::engine::CancelHandle;
use crate::params::{RECORDED_HISS_DB, SpellingMode, VOICE_QUALITY_DEFAULT, VoiceParams, head_size_factor};
use crate::prosody::{Delivery, Utterance};
use crate::text::{Frontend, Punctuation, breath_groups, marks};
use crate::{SAMPLE_RATE, silence};
use std::ops::Range;
use std::sync::Arc;

/// Output above this level is bent back softly instead of clipped.
const LIMIT_KNEE: f32 = 0.90;

/// `limited` output (the volume boost's) is already held under full scale and
/// is not bent again: a second knee would only add distortion.
fn to_sample(v: f32, limited: bool) -> i16 {
    let mut a = v.abs();
    if !limited && a > LIMIT_KNEE {
        a = LIMIT_KNEE + (1.0 - LIMIT_KNEE) * ((a - LIMIT_KNEE) / (1.0 - LIMIT_KNEE)).tanh();
    }
    (a.copysign(v) * 32767.0).clamp(-32768.0, 32767.0).round() as i16
}

/// Spectrum warp applied to the recordings for a voice character pitch. A
/// child's vocal tract is shorter than an adult's by less than its pitch is
/// higher: the formants move by the square root of the pitch factor (1.5 ->
/// 1.22, 0.75 -> 0.87).
pub fn formant_warp_for_pitch(pitch: f32) -> f32 {
    if pitch > 0.0 { pitch.sqrt() } else { 1.0 }
}

/// Synthesizes clauses with one recorded voice.
#[derive(Clone, Debug)]
pub struct ConcatSynthesizer {
    data: Arc<VoiceData>,
    params: VoiceParams,
    bank: Option<UnitBank>,
    /// Warp the bank is, or will be, built with (0: none chosen yet).
    bank_warp: f32,
    /// False while the bank for `bank_warp` is still to be built.
    analysed: bool,
    natural_f0: f32,
    /// The engine's request to stop: what is rendered so far is returned.
    cancel: CancelHandle,
}

impl ConcatSynthesizer {
    /// Creates the synthesizer and analyses the recordings.
    pub fn new(data: impl Into<Arc<VoiceData>>) -> Self {
        let mut synth = Self {
            data: data.into(),
            params: VoiceParams::default(),
            bank: None,
            bank_warp: 0.0,
            analysed: false,
            natural_f0: 0.0,
            cancel: CancelHandle::default(),
        };
        synth.ensure_bank();
        synth
    }

    /// As [`new`](Self::new), with the analysis left to the first synthesis.
    /// The engine sets a voice's parameters after it has made the
    /// synthesizer: a derived voice (a child, a grandfather) was analysed at
    /// the plain voice's warp, then at the one before it, then at its own,
    /// each time for a fifth of a second and more, where only the last
    /// analysis is used.
    pub fn deferred(data: impl Into<Arc<VoiceData>>) -> Self {
        let mut synth = Self {
            data: data.into(),
            params: VoiceParams::default(),
            bank: None,
            bank_warp: 0.0,
            analysed: false,
            natural_f0: 0.0,
            cancel: CancelHandle::default(),
        };
        synth.choose_warp();
        synth
    }

    /// The handle whose `cancel()` cuts a synthesis short: the engine's.
    pub fn set_cancel_handle(&mut self, cancel: CancelHandle) {
        self.cancel = cancel;
    }

    pub fn data(&self) -> &Arc<VoiceData> {
        &self.data
    }

    pub fn voice_params(&self) -> &VoiceParams {
        &self.params
    }

    pub fn set_voice_params(&mut self, params: &VoiceParams) {
        self.params = *params;
        self.params.clamp();
        self.choose_warp();
    }

    /// Pitch of the voice as recorded (Hz), 0 if no recordings are loaded.
    pub fn natural_f0(&self) -> f32 {
        self.natural_f0
    }

    /// The head size setting lengthens or shortens the vocal tract on top of
    /// the character pitch's warp; a new warp is taken only when it has moved
    /// (a settings change, not every clause), and the bank of the old one is
    /// then dropped. The warp is chosen at every change of the parameters, as
    /// it was when every change also analysed the recordings, so the warp a
    /// bank is built with does not depend on when it is built.
    fn choose_warp(&mut self) {
        let warp = formant_warp_for_pitch(self.params.pitch) * head_size_factor(self.params.head_size);
        if self.bank_warp > 0.0 && (warp - self.bank_warp).abs() < 1e-3 {
            return;
        }
        self.bank_warp = warp;
        self.bank = None;
        self.analysed = false;
    }

    /// Analyses the recordings for the warp chosen, unless that is done.
    fn ensure_bank(&mut self) {
        self.choose_warp();
        if self.analysed {
            return;
        }
        let warp = self.bank_warp;
        self.bank = UnitBank::build(&self.data, warp);
        self.analysed = true;
        // The bank's pitch is that of the warped recordings; the voice's own
        // is the unwarped one, and the character pitch is applied by the
        // planner.
        self.natural_f0 = self.bank.as_ref().map_or(120.0, UnitBank::base_f0) / warp;
    }

    /// Synthesizes one clause: `text` without its punctuation, which is
    /// `punct` and chooses the melody, with the settings and in the place
    /// `delivery` gives it. No pause is appended. The settings of the last
    /// part stay in the synthesizer.
    pub fn synthesize_clause(
        &mut self,
        frontend: &dyn Frontend,
        text: &[char],
        punct: Punctuation,
        delivery: &Delivery<'_>,
    ) -> Vec<i16> {
        if text.is_empty() {
            return Vec::new();
        }
        let letter_sounds = delivery.params(0).spelling_mode == SpellingMode::LetterSounds;
        let word_pauses = delivery.word_pause_ms > 0;
        let mut audio = Vec::new();
        // In breath groups, as the formant voices: the melody of a clause costs the square
        // of its length, and a stop is seen between two parts. A line of 10 kB without
        // punctuation took 17 s in which no stop had an effect (ISSUES.md I-272)
        let mut groups = breath_groups(text, punct).peekable();
        let mut delivery = *delivery;
        while let Some((group, punct, first)) = groups.next() {
            if self.cancel.is_cancelled() {
                break;
            }
            let mut utt = frontend.read(group, punct, letter_sounds, word_pauses);
            utt.sentence_initial = delivery.sentence_initial && first;
            // The short pauses inside the clause (a clock time, a numeric date, a
            // cell's address), as in the formant voices: the parts one after
            // another with a silence between them.
            let parts = delivery.parts(&utt, first, groups.peek().is_none());
            if word_pauses && !audio.is_empty() {
                audio.extend(silence(delivery.word_pause_ms)); // a new breath is a new word
            }
            for (k, part) in parts.iter().enumerate() {
                if self.cancel.is_cancelled() {
                    break;
                }
                let params = delivery.params(part.style);
                if params != self.params {
                    self.set_voice_params(&params);
                }
                self.ensure_bank();
                let samples = self.render_utterance(part);
                if samples.is_empty() {
                    continue;
                }
                audio.extend(samples);
                if k + 1 < parts.len() {
                    audio.extend(silence(delivery.pause_after(part, &params, true)));
                }
            }
            // The next group counts its changes of style from its own start
            delivery.first_style += marks::style_changes(group);
        }
        audio
    }

    /// The sound of one letter alone, for spelling by sounds; empty for an
    /// unknown letter.
    pub fn synthesize_letter_sound(&mut self, frontend: &dyn Frontend, letter: &[char]) -> Vec<i16> {
        if letter.is_empty() {
            return Vec::new();
        }
        self.ensure_bank();
        self.render_utterance(&frontend.letter_sound(letter))
    }

    /// Renders one utterance.
    pub fn render_utterance(&self, utt: &Utterance) -> Vec<i16> {
        let Some(bank) = self.bank.as_ref().filter(|_| !utt.phones.is_empty()) else { return Vec::new() };
        let params = &self.params;
        let fs = if self.data.sample_rate() > 0 { self.data.sample_rate() } else { SAMPLE_RATE };
        let plan = plan_clause(utt, bank, params, self.natural_f0, fs);
        if plan.segments.is_empty() {
            return Vec::new();
        }

        // A breath group can be half a minute long: a look at the request to
        // stop before each of the passes over it.
        if self.cancel.is_cancelled() {
            return Vec::new();
        }
        let mut wave = render(&plan.segments, &plan.contour, fs, plan.total_samples);
        if self.cancel.is_cancelled() {
            return Vec::new();
        }

        // Cut the tail back to the clause plus whatever the last window left.
        let end = plan.total_samples.ceil() as usize;
        let sounding = wave.iter().rposition(|sample| sample.abs() >= 1e-4).map_or(0, |last| last + 1);
        wave.truncate(end.max(sounding));

        tilt_brightness(&mut wave, fs, params.brightness);

        // The volume boost raises the level before the volume and holds the
        // peaks under its ceiling. The plain output goes through the same
        // limiter at unity gain after the volume, with its ceiling at the
        // soft knee: the recordings touch full scale, and at full volume
        // Vlado and Đedo (then made of Vlado's recordings) drove the knee so
        // hard that above 5 kHz half of Đedo's sound was its distortion
        // (November 2026). The limiter's gain
        // moves only between syllables, so nothing is waveshaped, and an
        // utterance that stays under the knee, between the samples too, is
        // bit for bit what it was (every lower volume included).
        // The friction to hold as the planner laid it out, with the
        // 5 ms their windows reach into the sounds around them.
        let reach = fs as usize / 200;
        let hiss: Vec<Range<usize>> = plan
            .segments
            .iter()
            .filter(|segment| segment.hiss)
            .map(|segment| {
                (segment.start as usize).saturating_sub(reach)..(segment.start + segment.length) as usize + reach
            })
            .collect();
        let boosted = params.volume_boost;
        if boosted {
            // Bass, midrange and treble before the boost, whose limiter holds
            // what they raise (and whose hiss hold keeps the sibilants under
            // the vowels, as boost mode is meant to)
            shape_tone(&mut wave, fs, params.bass, params.mid, params.treble);
            boost_volume_in(&mut wave, fs, &Boost::default(), Some(&hiss));
        } else {
            if RECORDED_HISS_DB < 0.0 {
                // The hissing consonants of the recordings stand level with
                // the vowels: the plain output holds them where a commercial
                // recorded voice has them; boost mode has its own, lower hold.
                // Both hold the sibilants and f alone, and let go where they
                // end.
                limit_hiss_in(&mut wave, fs as f32, RECORDED_HISS_DB, Some(&hiss));
            }
            // Bass, midrange and treble after the hold, which would take back
            // most of a raised treble (it holds the sibilants against the
            // vowels), and before the limiter below, which holds what they
            // raise
            shape_tone(&mut wave, fs, params.bass, params.mid, params.treble);
        }
        // A raised bass rings on behind the last sound; cut off there, every clause ended in
        // a jump of up to a tenth of full scale, a tick before its pause (ISSUES.md I-273).
        // The clause keeps its length, so the ring fades out in its last 10 ms.
        if [params.bass, params.mid, params.treble] != [VOICE_QUALITY_DEFAULT; 3] {
            let fade = (fs as usize / 100).min(wave.len());
            for (k, sample) in wave.iter_mut().rev().take(fade).enumerate() {
                *sample *= k as f32 / fade as f32;
            }
        }
        wave.iter_mut().for_each(|x| *x *= params.volume);
        if !boosted {
            boost_volume(&mut wave, fs, &Boost::limiter(LIMIT_KNEE));
        }
        wave.into_iter().map(|x| to_sample(x, boosted)).collect()
    }
}
