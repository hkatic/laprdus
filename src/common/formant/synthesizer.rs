//! Rule-based formant speech synthesis: one clause at a time.
//!
//! Rate, pitch and volume are applied at the source (segment durations,
//! fundamental frequency, output gain), so there is no time-stretching or
//! pitch-shifting artefact at any setting.

use super::builder::{ClauseBuilder, Melody};
use super::klatt::KlattSynth;
use super::singing::Note;
use super::voice::FormantVoice;
use crate::audio::boost::{Boost, boost_volume};
use crate::audio::brightness::tilt_brightness;
use crate::audio::tone::shape_tone;
use crate::engine::CancelHandle;
use crate::params::{SpellingMode, VoiceParams, volume_boost_cut};
use crate::prosody::{Delivery, Utterance};
use crate::text::{Frontend, Punctuation, breath_groups, marks};
use crate::{SAMPLE_RATE, silence};

/// Output level, set so the formant voices are about as loud as the recorded
/// ones. Samples below `LIMIT_KNEE` pass unchanged; the few peaks above it
/// are rounded off instead of clipped.
const OUTPUT_GAIN: f32 = 0.28;
const LIMIT_KNEE: f32 = 0.8;

/// Synthesizes clauses with one formant voice.
#[derive(Clone, Debug)]
pub struct FormantSynthesizer {
    voice: FormantVoice,
    synth: KlattSynth,
    /// Singing presets: the song ...
    melody: Vec<Note>,
    /// ... and the next note to sing.
    cursor: usize,
    /// The engine's request to stop: what is rendered so far is returned.
    cancel: CancelHandle,
}

/// Frames rendered between two looks at the request to stop: about a second
/// of sound.
const FRAMES_PER_CANCEL_CHECK: usize = 512;

impl FormantSynthesizer {
    pub fn new(voice: &FormantVoice) -> Self {
        Self {
            voice: *voice,
            synth: KlattSynth::new(&voice.quality(&VoiceParams::default())),
            melody: voice.singing.map_or_else(Vec::new, |style| style.song.notes()),
            cursor: 0,
            cancel: CancelHandle::default(),
        }
    }

    /// The handle whose `cancel()` cuts a synthesis short: the engine's.
    pub fn set_cancel_handle(&mut self, cancel: CancelHandle) {
        self.cancel = cancel;
    }

    pub fn voice(&self) -> &FormantVoice {
        &self.voice
    }

    /// True for the singing presets.
    pub fn is_singing(&self) -> bool {
        self.voice.singing.is_some()
    }

    /// Singing presets: start the song from its first note again. Called at
    /// the start of every utterance, so each one begins the song, and the
    /// clauses of one utterance continue it.
    pub fn rewind_song(&mut self) {
        self.cursor = 0;
    }

    /// Synthesizes a clause: `text` without its final punctuation mark, which
    /// is `punct`, with the settings and in the place `delivery` gives it. A
    /// singing preset makes no pause inside a clause and sings it in the
    /// style it begins in. Returns 16-bit mono audio at [`SAMPLE_RATE`],
    /// without a trailing pause.
    pub fn synthesize_clause(
        &mut self,
        frontend: &dyn Frontend,
        text: &[char],
        punct: Punctuation,
        delivery: &Delivery<'_>,
    ) -> Vec<i16> {
        let mut audio = Vec::new();
        let letter_sounds = delivery.params(0).spelling_mode == SpellingMode::LetterSounds;
        let mut groups = breath_groups(text, punct).peekable();
        let mut delivery = *delivery;
        while let Some((group, punct, first)) = groups.next() {
            if self.cancel.is_cancelled() {
                break;
            }
            // A song has no place for a pause of the text: its rests are the song's.
            let word_pauses = delivery.word_pause_ms > 0 && !self.is_singing();
            let mut utt = frontend.read(group, punct, letter_sounds, word_pauses);
            utt.sentence_initial = delivery.sentence_initial && first;
            if self.is_singing() {
                let style = utt.phones.first().map_or(0, |phone| phone.style);
                self.render_utterance(&utt, &delivery.params(style), &mut audio, true);
                delivery.first_style += marks::style_changes(group);
                continue;
            }
            // The short pauses inside the clause: the parts are rendered one
            // after another, so that the sounds before a pause end as they do
            // before any pause, with a silence between them.
            let parts = delivery.parts(&utt, first, groups.peek().is_none());
            if word_pauses && !audio.is_empty() {
                audio.extend(silence(delivery.word_pause_ms)); // a new breath is a new word
            }
            for (k, part) in parts.iter().enumerate() {
                if self.cancel.is_cancelled() {
                    break;
                }
                let before = audio.len();
                let params = delivery.params(part.style);
                self.render_utterance(part, &params, &mut audio, false);
                if k + 1 < parts.len() && audio.len() > before {
                    audio.extend(silence(delivery.pause_after(part, &params, false)));
                }
            }
            // The next group counts its changes of style from its own start
            delivery.first_style += marks::style_changes(group);
        }
        audio
    }

    /// The sound of one letter alone, for spelling by sounds. Spoken, not
    /// sung, by every preset: the singing presets leave their song alone.
    /// Empty for an unknown letter.
    pub fn synthesize_letter_sound(
        &mut self,
        frontend: &dyn Frontend,
        letter: &[char],
        params: &VoiceParams,
    ) -> Vec<i16> {
        let mut audio = Vec::new();
        self.render_utterance(&frontend.letter_sound(letter), params, &mut audio, false);
        audio
    }

    /// Renders one utterance and appends it to `audio`.
    pub fn render_utterance(&mut self, utt: &Utterance, params: &VoiceParams, audio: &mut Vec<i16>, sing: bool) {
        if utt.phones.is_empty() {
            return;
        }

        // The user's voice quality settings (head size, breathiness,
        // roughness, brightness) shape the voice and the synthesizer per
        // utterance; at their defaults of 50 both are the speaker's own.
        let voice = self.voice.with_quality(params);
        let melody = sing.then_some(Melody { notes: &self.melody, cursor: &mut self.cursor });
        let frames = ClauseBuilder::new(&voice, params, utt, melody).build();
        if frames.is_empty() {
            return;
        }

        let mut pcm = Vec::new();
        self.synth.set_quality(&voice.quality(params));
        self.synth.reset();
        // In slices, which the synthesizer's state carries across: the same
        // samples as in one call, with a look at the request to stop between.
        for slice in frames.chunks(FRAMES_PER_CANCEL_CHECK) {
            if self.cancel.is_cancelled() {
                return;
            }
            self.synth.render(slice, &mut pcm);
        }

        // Brightness reaches the whole output, the frication and the bursts
        // too (the source emphasis shapes the voicing alone). 50 leaves it out.
        tilt_brightness(&mut pcm, SAMPLE_RATE, params.brightness);
        shape_tone(&mut pcm, SAMPLE_RATE, params.bass, params.mid, params.treble);
        // The hall of a singing preset is cut before it is silent, and ended in a click, most of
        // all behind a letter that it spells (ISSUES.md I-273): it fades out in the last 10 ms
        if voice.singing.is_some_and(|style| style.reverb > 0.0) {
            let fade = (SAMPLE_RATE as usize / 100).min(pcm.len());
            for (k, sample) in pcm.iter_mut().rev().take(fade).enumerate() {
                *sample *= k as f32 / fade as f32;
            }
        }

        // The volume boost above 50 raises the level before the volume and
        // holds the peaks; the soft knee below is for the plain output only,
        // since bending the limited signal a second time would add distortion
        // of its own.
        let volume = params.volume.clamp(0.0, 1.0);
        let boost = Boost::at(params.volume_boost, LIMIT_KNEE);
        let gain = if let Some(boost) = &boost {
            pcm.iter_mut().for_each(|sample| *sample *= OUTPUT_GAIN);
            boost_volume(&mut pcm, SAMPLE_RATE, boost);
            volume
        } else {
            OUTPUT_GAIN * volume * volume_boost_cut(params.volume_boost)
        };
        pcm.iter_mut().for_each(|sample| *sample *= gain);
        // The plain output goes through the boost's limiter at unity gain
        // with its ceiling at the soft knee: breathiness 0 and brightness 100
        // raise the peaks, and the knee bent them into distortion (a
        // waveshaping residual of -17 to -21 dB on a paragraph, November
        // 2026). The gain moves only between syllables; output under the knee
        // is unchanged.
        if boost.is_none() {
            boost_volume(&mut pcm, SAMPLE_RATE, &Boost::limiter(LIMIT_KNEE));
        }
        audio.extend(pcm.into_iter().map(|sample| {
            let mut x = sample;
            if boost.is_none() && x.abs() > LIMIT_KNEE {
                let over = (x.abs() - LIMIT_KNEE) / (1.0 - LIMIT_KNEE);
                x = (LIMIT_KNEE + (1.0 - LIMIT_KNEE) * over.tanh()).copysign(x);
            }
            (x.clamp(-1.0, 1.0) * 32000.0).round() as i16
        }));
    }
}
