//! How English sounds: the length of every sound, the segments it is made
//! of, and the melody of a clause in each accent.
//!
//! Nothing here is taken from the other languages of the engine. The model
//! of the durations is Klatt's (K79); the values of the consonants are in
//! `phones.rs`, those of each accent's vowels in `acoustics.rs`, and the
//! melody has its own section below. `docs/english.md` names every source by
//! its key, with what is measured, what is a choice and what is provisional
//! (written without a source, to be replaced by a measurement).

use super::accent::Accent;
use super::acoustics::{self, DARK_L, FINAL_R, FINAL_SCHWA_AU};
use super::frontend::{prominence, tune};
use crate::formant::phones::{NoiseSpec, Ph, PhClass, Phone};
use crate::formant::realization::{Levels, Part, Realization, Sound};
use crate::prosody::intonation::Syllable;
use crate::prosody::{ClauseKind, Utterance};

/// English in one accent.
pub(super) struct English {
    pub accent: Accent,
}

pub(super) static US: English = English { accent: Accent::Us };
pub(super) static GB: English = English { accent: Accent::Gb };
pub(super) static AU: English = English { accent: Accent::Au };

// ---------------------------------------------------------------------------
// Where a sound stands
// ---------------------------------------------------------------------------

/// Where a phone stands in its syllable, word and phrase.
#[derive(Clone, Copy, Debug, Default)]
struct Place {
    /// The first and the last phone of its word.
    word_initial: bool,
    word_final: bool,
    /// The phones of its syllable: the first, the one that carries it, the
    /// last.
    first: usize,
    nucleus: usize,
    last: usize,
    /// Its syllable is the last, or neither the first nor the last, of its
    /// word, and the word has more than one.
    word_final_syllable: bool,
    word_medial_syllable: bool,
    polysyllabic: bool,
    /// Its syllable is the last of a phrase, and the last before a pause.
    phrase_final: bool,
    clause_final: bool,
    /// How much its syllable stands out (`frontend::prominence`).
    level: u8,
}

fn is_consonant(phone: &Phone) -> bool {
    !phone.ph.is_vowel()
}

#[allow(clippy::needless_range_loop)] // the loops index the phones and their places by one counter
fn places(utt: &Utterance) -> Vec<Place> {
    let phones = &utt.phones;
    let n = phones.len();
    let mut out = vec![Place::default(); n];
    if n == 0 {
        return out;
    }
    // Syllables: runs of one syllable number
    let mut i = 0;
    while i < n {
        let mut end = i + 1;
        while end < n && phones[end].syllable == phones[i].syllable && !phones[end].word_start {
            end += 1;
        }
        let nucleus = (i..end).find(|&k| phones[k].nucleus).unwrap_or(i);
        let level = phones[i..end].iter().map(|phone| phone.prominence).max().unwrap_or(0);
        for place in &mut out[i..end] {
            place.first = i;
            place.nucleus = nucleus;
            place.last = end - 1;
            place.level = level;
        }
        i = end;
    }
    // Words: from one `word_start` to the next
    let mut words: Vec<(usize, usize)> = Vec::new();
    let mut begin = 0;
    for k in 1..=n {
        if k == n || phones[k].word_start {
            words.push((begin, k));
            begin = k;
        }
    }
    let weak = |&(begin, end): &(usize, usize)| out[begin..end].iter().all(|place| place.level == prominence::NONE);
    // The end of a phrase: the end of the clause, and a word that stands out
    // before one that does not (the old man | is reading | a book), which is
    // where a noun or verb group ends. K79 takes its phrases from the syntax
    // and makes no boundary after a group with only one such word; the count
    // does the same.
    let mut phrase_final = vec![false; words.len()];
    let mut strong_words = 0;
    for w in 0..words.len() {
        if !weak(&words[w]) {
            strong_words += 1;
        }
        let last = w + 1 == words.len();
        if last || (!weak(&words[w]) && weak(&words[w + 1]) && strong_words >= 2) {
            phrase_final[w] = true;
            strong_words = 0;
        }
    }
    for (w, &(begin, end)) in words.iter().enumerate() {
        let first_syllable = out[begin].first;
        let last_syllable = out[end - 1].first;
        let polysyllabic = first_syllable != last_syllable;
        for k in begin..end {
            let place = &mut out[k];
            place.word_initial = k == begin;
            place.word_final = k + 1 == end;
            place.polysyllabic = polysyllabic;
            place.word_final_syllable = place.first == last_syllable;
            place.word_medial_syllable = polysyllabic && place.first != first_syllable && place.first != last_syllable;
            place.phrase_final = phrase_final[w] && place.word_final_syllable;
            // A short pause inside a clause (the parts of a time or date)
            // ends a phrase and lengthens nothing
            place.clause_final = w + 1 == words.len() && place.word_final_syllable && !utt.minor_break;
        }
    }
    out
}

// ---------------------------------------------------------------------------
// Durations (K79)
// ---------------------------------------------------------------------------

fn is_voiceless_stop(ph: Ph) -> bool {
    matches!(ph, Ph::EnP | Ph::EnT | Ph::EnK)
}

fn is_voiced_stop(ph: Ph) -> bool {
    matches!(ph, Ph::EnB | Ph::EnD | Ph::EnG)
}

fn is_stop(ph: Ph) -> bool {
    is_voiceless_stop(ph) || is_voiced_stop(ph)
}

fn is_liquid_or_glide(ph: Ph) -> bool {
    matches!(ph, Ph::EnL | Ph::EnR | Ph::EnW | Ph::EnJ)
}

fn is_nasal(ph: Ph) -> bool {
    matches!(ph, Ph::EnM | Ph::EnN | Ph::EnNg)
}

fn is_sonorant(ph: Ph) -> bool {
    ph.is_vowel() || is_liquid_or_glide(ph) || is_nasal(ph)
}

/// Whether the sound is made with the voice: what a b, d or g between two of
/// them keeps its own voice from.
fn is_voiced(ph: Ph) -> bool {
    is_sonorant(ph)
        || is_voiced_stop(ph)
        || matches!(ph, Ph::EnV | Ph::EnDh | Ph::EnZ | Ph::EnZh | Ph::EnJh | Ph::EnFlap)
}

/// The time from the release of a stop to the voice of the next sound (ms),
/// for p, t, k and b, d, g, at the head of a stressed syllable and
/// elsewhere.
///
/// - General American: Lisker and Abramson 1967, sentences read by ten
///   speakers (LA67, Figs. 3.1 to 3.3): p 35, t 48, k 55 before a stressed
///   vowel and 34, 40, 45 before an unstressed one; b 10, d 10, g 20.
/// - General Australian: Millasseau et al. 2019 (MI19 Table 2) measured
///   words in a frame, 63, 78, 77 and 9, 15, 24. Their p, t, k are scaled to
///   running speech by what LA67's sentences are of Lisker and Abramson
///   1964's single words (0.60, 0.69, 0.69): a derived value. Without
///   stress: by Antoniou et al. 2010's ratio of the position after the
///   stress to the one before it (AN10 Table 6: 0.78 for p, 0.92 for t; k as
///   t).
/// - Standard Southern British: no source was read. The American values
///   stand in (provisional).
fn voice_onset(ph: Ph, stressed: bool, accent: Accent) -> f32 {
    let australian = accent == Accent::Au;
    match (ph, stressed, australian) {
        (Ph::EnP, true, false) => 35.0,
        (Ph::EnT, true, false) => 48.0,
        (Ph::EnK, true, false) => 55.0,
        (Ph::EnP, false, false) => 34.0,
        (Ph::EnT, false, false) => 40.0,
        (Ph::EnK, false, false) => 45.0,
        (Ph::EnP, true, true) => 38.0,
        (Ph::EnT, true, true) => 54.0,
        (Ph::EnK, true, true) => 53.0,
        (Ph::EnP, false, true) => 30.0,
        (Ph::EnT, false, true) => 50.0,
        (Ph::EnK, false, true) => 49.0,
        (Ph::EnB, _, false) => 10.0,
        (Ph::EnD, _, false) => 10.0,
        (Ph::EnG, _, false) => 20.0,
        (Ph::EnB, _, true) => 9.0,
        (Ph::EnD, _, true) => 15.0,
        (Ph::EnG, _, true) => 24.0,
        _ => 0.0,
    }
}

/// What the time from the release of a stop to the voice is before r, l or
/// w of what it is before a vowel. K73b Table VII-1 (p. 126; three men, five
/// words each in a sentence frame): p 47 ms, pr 60, pl 61; t 64, tr 93, tw
/// 104; k 70, kr 85, kl 77, kw 93; b 7, br 12, bl 9; d 14, dr 23; g 23, gr
/// 32, gl 23. A cluster he did not measure, and every stop before j, has the
/// mean of its stop's (provisional).
fn cluster_onset(stop: Ph, next: Ph) -> f32 {
    match (stop, next) {
        (Ph::EnP, Ph::EnR) => 60.0 / 47.0,
        (Ph::EnP, Ph::EnL) => 61.0 / 47.0,
        (Ph::EnP, _) => 1.29,
        (Ph::EnT, Ph::EnR) => 93.0 / 64.0,
        (Ph::EnT, Ph::EnW) => 104.0 / 64.0,
        (Ph::EnT, _) => 1.54,
        (Ph::EnK, Ph::EnR) => 85.0 / 70.0,
        (Ph::EnK, Ph::EnL) => 77.0 / 70.0,
        (Ph::EnK, Ph::EnW) => 93.0 / 70.0,
        (Ph::EnK, _) => 1.21,
        (Ph::EnB, Ph::EnR) => 12.0 / 7.0,
        (Ph::EnB, Ph::EnL) => 9.0 / 7.0,
        (Ph::EnB, _) => 1.5,
        (Ph::EnD, _) => 23.0 / 14.0,
        (Ph::EnG, Ph::EnR) => 32.0 / 23.0,
        (Ph::EnG, Ph::EnL) => 1.0,
        (Ph::EnG, _) => 1.2,
        _ => 1.0,
    }
}

/// The same after s: sp 11 ms, spr 18, spl 16; st 23, str 37; sk 30, skr 35,
/// skw 39 (K73b Table VII-1).
fn cluster_onset_after_s(stop: Ph, next: Ph) -> f32 {
    match (stop, next) {
        (Ph::EnP, Ph::EnR) => 18.0 / 11.0,
        (Ph::EnP, _) => 16.0 / 11.0,
        (Ph::EnT, _) => 37.0 / 23.0,
        (Ph::EnK, Ph::EnR) => 35.0 / 30.0,
        (Ph::EnK, _) => 39.0 / 30.0,
        _ => 1.0,
    }
}

/// What the time from the release to the voice of p, t, k after s is of
/// their own without it: sp 11 of p 47 ms, st 23 of t 64, sk 30 of k 70
/// (K73b Table VII-1): "a brief interval of aspiration was frequently seen
/// in these nominally voiceless consonants, whereas no such interval was
/// found in the voiced-stop data" (p. 127).
fn onset_after_s(stop: Ph) -> f32 {
    match stop {
        Ph::EnP => 11.0 / 47.0,
        Ph::EnT => 23.0 / 64.0,
        _ => 30.0 / 70.0,
    }
}

/// The share of the time from the release to the voice that is the burst,
/// the friction where the stop was made, before the breath: K73b Table VII-3
/// (p. 127) has the burst of t 24 ms of its 64, tr 31 of 93, tw 22 of 104; k
/// 37 of 70, kr 41 of 85, kl 23 of 77, kw 20 of 93. The burst of p could not
/// be told from its breath there: three tenths (provisional).
fn burst_share(stop: Ph, next: Option<Ph>) -> f32 {
    match (stop, next) {
        (Ph::EnT, Some(Ph::EnR)) => 31.0 / 93.0,
        (Ph::EnT, Some(Ph::EnW)) => 22.0 / 104.0,
        (Ph::EnT, _) => 24.0 / 64.0,
        (Ph::EnK, Some(Ph::EnR)) => 41.0 / 85.0,
        (Ph::EnK, Some(Ph::EnL)) => 23.0 / 77.0,
        (Ph::EnK, Some(Ph::EnW)) => 20.0 / 93.0,
        (Ph::EnK, _) => 37.0 / 70.0,
        _ => 0.3,
    }
}

/// What is left with the voice of an r, l or w after the breath of p, t or
/// k (ms): K73a Table XIX-3 (p. 256) has the sound with the burst and the
/// breath before it, pr 97 ms, tr 125, kr 108, pl 83, kl 95, tw 135, kw 117
/// (the same words and men as K73b), and less K73b's times to the voice
/// that leaves 37, 32, 23, 22, 18, 31 and 24 ms: 27 in the mean.
const VOICED_REST: f32 = 27.0;

/// How a stop ends.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Release {
    /// Held: the next sound is made before the stop is let go.
    None,
    /// A burst, and the voice follows at once (b, d, g; p, t, k after s).
    Short(f32),
    /// A burst and breath before the voice (p, t, k).
    Aspirated(f32),
}

impl English {
    /// The burst of k and g has its strongest part at the second formant
    /// where the vowel or sonorant after it is not front
    /// (`phones::VELAR_BACK_BURST`), and the row's elsewhere.
    fn burst_spectrum(&self, utt: &Utterance, place: &[Place], i: usize) -> Option<NoiseSpec> {
        if !matches!(utt.phones[i].ph, Ph::EnK | Ph::EnG) {
            return None;
        }
        let onset = i < place[i].nucleus;
        // Onset velar before a liquid or glide (quick, clean, cream, Michael, queue)
        if onset {
            if let Some(next) = utt.phones.get(i + 1).filter(|n| !n.word_start) {
                match next.ph {
                    Ph::EnW | Ph::EnL | Ph::EnR => return Some(super::phones::VELAR_BACK_BURST),
                    Ph::EnJ => return None,
                    _ => {}
                }
            }
        }
        let nucleus = place[i].nucleus;
        let carrier = utt.phones.get(nucleus)?;
        if carrier.ph == Ph::EnL {
            return Some(super::phones::VELAR_BACK_BURST);
        }
        if !carrier.ph.is_vowel() {
            return None;
        }
        let vowel = acoustics::vowel(carrier.ph, self.accent);
        // The end of the vowel the stop closes, the start of the one it opens
        let beside = if i > nucleus { vowel.end.unwrap_or(vowel.start) } else { vowel.start };
        (beside[1] < FRONT_VOWEL_F2).then_some(super::phones::VELAR_BACK_BURST)
    }

    /// How the stop at `i` ends, with the time its release takes at the
    /// normal rate.
    fn release(&self, utt: &Utterance, place: &[Place], i: usize) -> Release {
        let phones = &utt.phones;
        let ph = phones[i].ph;
        let next = utt.after(i).map(|phone| phone.ph);
        let previous = utt.before(i).map(|phone| phone.ph);
        // Only geminate identical stops (what time, book club) and stops before
        // a glottal stop hold without a burst. Before a different stop or
        // affricate (fact, doctor, laptop, update, looked, products), give a
        // brief, soft release burst so the first consonant is never swallowed.
        if matches!(next, Some(n) if n == ph || n == Ph::EnGlottal) {
            return Release::None;
        }
        let cluster_stop = match next {
            Some(next) if is_stop(next) || matches!(next, Ph::EnCh | Ph::EnJh) => true,
            Some(next) if self.accent == Accent::Au && place[i].word_final => next.is_obstruent(),
            _ => false,
        };
        if cluster_stop {
            return Release::Short(if is_voiced_stop(ph) { 7.0 } else { 10.0 });
        }
        let onset = i < place[i].nucleus;
        // The r, l, w or j the stop begins a syllable with
        let glide = phones.get(i + 1).filter(|next| onset && !next.word_start && is_liquid_or_glide(next.ph));
        if is_voiced_stop(ph) {
            let vot = voice_onset(ph, true, self.accent);
            return Release::Short(glide.map_or(vot, |next| vot * cluster_onset(ph, next.ph)));
        }
        // After s in one syllable p, t and k have next to no breath (spin,
        // stay, sky)
        if previous == Some(Ph::EnS) && place[i].first != i {
            let vot = voice_onset(ph, true, self.accent) * onset_after_s(ph);
            return Release::Short(glide.map_or(vot, |next| vot * cluster_onset_after_s(ph, next.ph)));
        }
        let stressed = place[i].level >= prominence::SECONDARY && onset;
        let full = stressed || place[i].word_initial;
        let vot = voice_onset(ph, full, self.accent);
        // Before a syllabic lateral (Michael, bottle, pickle) a voiceless stop
        // is laterally released with a brief VOT rather than full aspiration.
        if glide.is_some_and(|next| next.nucleus && next.ph == Ph::EnL) {
            return Release::Aspirated(vot * 0.55);
        }
        // At the end of a syllable the breath is short (provisional: half)
        Release::Aspirated(match glide {
            Some(next) => vot * cluster_onset(ph, next.ph),
            None if onset => vot,
            None => vot * 0.5,
        })
    }

    /// The inherent and the shortest duration of the phone at `i` (K79 Table
    /// 1; the vowels by accent).
    fn inherent(&self, utt: &Utterance, place: &[Place], i: usize) -> (f32, f32) {
        let phone = &utt.phones[i];
        let ph = phone.ph;
        if ph.is_vowel() {
            let vowel = acoustics::vowel(ph, self.accent);
            return (vowel.inherent, vowel.shortest);
        }
        let before_vowel = utt.phones.get(i + 1).is_some_and(|next| next.ph.is_vowel() && !next.word_start);
        match ph {
            // The syllabic l, m, n: clear, resonant endings (Michael, bottle, button)
            Ph::EnL if phone.nucleus => (145.0, 82.0),
            Ph::EnM if phone.nucleus => (140.0, 80.0),
            Ph::EnN if phone.nucleus => (140.0, 75.0),
            // The l after a vowel (K79's LX)
            Ph::EnL if i > place[i].nucleus && !before_vowel => (85.0, 60.0),
            // Glottally-reinforced stop closure before syllabic n (button, certain)
            Ph::EnGlottal => (38.0, 25.0),
            _ => {
                let row = ph.def();
                (row.dur, row.min_dur)
            }
        }
    }

    /// The durations at the normal rate, before the time of a stop's release
    /// is taken from the sound after it.
    fn rule_durations(&self, utt: &Utterance, place: &[Place]) -> Vec<f32> {
        let phones = &utt.phones;
        let n = phones.len();
        let mut out = Vec::with_capacity(n);
        for i in 0..n {
            let phone = &phones[i];
            let at = &place[i];
            let ph = phone.ph;
            let syllabic = phone.nucleus;
            let (inherent, mut shortest) = self.inherent(utt, place, i);
            let previous = utt.before(i);
            let next = utt.after(i);
            let stressed = at.level >= prominence::STRESSED;
            let unstressed = at.level == prominence::NONE;
            let mut percent = 100.0f32;
            let mut rule = |share: f32| percent *= share / 100.0;

            // 2. The last syllable before a pause: its vowel and what follows
            // it. White's speakers of southern British English lengthened the
            // vowel of a last stressed monosyllable by 33 to 43 % and the last
            // syllable of a longer word by 20 to 35 % (WH ch. 4): 138 and 128
            // for British English; K79's 140 for American; Australian has no
            // source and takes K79's (provisional).
            if at.clause_final && i >= at.nucleus {
                rule(match self.accent {
                    Accent::Gb if at.polysyllabic => 118.0,
                    Accent::Gb => 126.0,
                    _ => 124.0,
                });
            }
            // 3. A syllabic sound not at the end of a phrase; a liquid or
            // nasal after the vowel at the end of one
            if syllabic && !at.phrase_final {
                rule(80.0);
            }
            if !syllabic && at.phrase_final && i > at.nucleus && (is_liquid_or_glide(ph) || is_nasal(ph)) {
                rule(140.0);
            }
            // 4. and 5. A syllabic sound not in the last syllable of its
            // word; in a word of more than one syllable
            if syllabic && !at.word_final_syllable {
                rule(88.0);
            }
            if syllabic && at.polysyllabic {
                rule(86.0);
            }
            // 6. A consonant that does not begin its word
            if !syllabic && !at.word_initial {
                rule(88.0);
            }
            // 7. Without stress: keep unstressed words on a steady, audible rhythm
            if unstressed {
                shortest *= 0.72;
            }
            if syllabic && at.level <= prominence::SECONDARY {
                rule(if at.word_medial_syllable { 68.0 } else { 82.0 });
            } else if !syllabic && unstressed {
                rule(78.0);
            }
            // 8. A vowel with emphasis: the word a host marked, and the main
            // accent of an exclamation ("the more emphatic or excited
            // versions being higher pitched, louder, and slower", LP84
            // p. 169)
            let exclaimed = utt.kind == ClauseKind::Exclamation && at.level >= prominence::NUCLEUS;
            if syllabic && (at.level >= prominence::FOCUS || exclaimed) {
                rule(148.0);
            }
            // 9. A vowel by what follows it in the word
            if ph.is_vowel() {
                let after = next.filter(|next| !next.word_start).map(|next| next.ph);
                let share = match after {
                    None => 120.0,
                    Some(Ph::EnV | Ph::EnDh | Ph::EnZ | Ph::EnZh) => 160.0,
                    Some(Ph::EnB | Ph::EnD | Ph::EnG) => 120.0,
                    Some(after) if is_nasal(after) => 85.0,
                    Some(Ph::EnP | Ph::EnT | Ph::EnK | Ph::EnGlottal) => 70.0,
                    Some(_) => 100.0,
                };
                rule(if at.phrase_final { share } else { 70.0 + 0.3 * share });
            }
            // 10. Next to its like, whatever the word (the pause apart)
            let vowel_before = previous.is_some_and(|previous| previous.ph.is_vowel());
            let vowel_after = next.is_some_and(|next| next.ph.is_vowel());
            let consonant_before = previous.is_some_and(is_consonant);
            let consonant_after = next.is_some_and(is_consonant);
            if ph.is_vowel() {
                if vowel_after {
                    rule(120.0);
                }
                if vowel_before {
                    rule(70.0);
                }
            } else if consonant_before && consonant_after {
                rule(65.0);
            } else if consonant_before || consonant_after {
                rule(76.0);
            }
            let mut ms = (inherent - shortest) * percent / 100.0 + shortest;
            // 11. A stressed vowel or sonorant after a stop with breath
            if is_sonorant(ph)
                && stressed
                && previous.is_some_and(|previous| is_voiceless_stop(previous.ph))
                && matches!(self.release(utt, place, i - 1), Release::Aspirated(_))
            {
                ms += 25.0;
            }
            out.push(ms);
        }
        out
    }

    /// The time of the release of the stop at `i` at a rate, and the least
    /// the sound after it keeps.
    fn release_ms(release: Release, speed: f32) -> f32 {
        match release {
            Release::None => 0.0,
            // The breath shortens less than the sounds do when speech is
            // fast, or p would be heard as b (provisional: by the square
            // root of the rate)
            Release::Short(ms) | Release::Aspirated(ms) => {
                if speed > 1.0 {
                    ms / speed.sqrt()
                } else {
                    ms
                }
            }
        }
    }
}

// ---------------------------------------------------------------------------
// Levels. The fricatives are set against JWW00 Table V (p. 1259: the rms of
// the whole noise less that of the vowel where it is loudest; twenty
// speakers of American English) with `tools/english/levels.py`, which
// measures the engine's output the same way: f -20.8, v -13.1, θ -21.9,
// ð -14.0, s -11.0, z -9.0, ʃ -9.9, ʒ -8.3 dB; the engine has them within
// 1 dB. The friction of a voiced one is that of its voiceless partner less
// what JWW00's "relative amplitude" gives (Fig. 7: z 0.3 dB over s, ʒ 1.8
// under ʃ, v 2.9 under f, ð the same as θ), and its voice makes up the rest
// of its level, which comes to 13 dB under the vowel, K80's AV 47 against
// 60 (p. 986). Nothing was read for British or Australian fricatives: the
// same levels. The bursts are set against Z76 (`burst()`). The breath and
// h are provisional: no measured level was read.
// ---------------------------------------------------------------------------

/// The voice of a vowel by how much its syllable stands out: keeps unstressed
/// words clearly audible while preserving natural stress contrast.
fn vowel_level(level: u8) -> f32 {
    match level {
        prominence::NONE => 0.82,
        prominence::SECONDARY => 0.92,
        _ => 1.0,
    }
}

/// The friction and the voice of a fricative.
fn friction(ph: Ph) -> (f32, f32) {
    match ph {
        Ph::EnS => (0.44, 0.0),
        Ph::EnSh => (0.52, 0.0),
        Ph::EnF => (0.10, 0.0),
        Ph::EnTh => (0.115, 0.0),
        Ph::EnZ => (0.44, 0.32),
        Ph::EnZh => (0.44, 0.37),
        Ph::EnV => (0.085, 0.32),
        Ph::EnDh => (0.10, 0.34),
        _ => (0.0, 0.0),
    }
}

/// The burst of a stop: its level and how fast it dies away (ms).
fn burst(ph: Ph) -> (f32, f32) {
    match ph {
        Ph::EnP => (0.14, 5.0),
        Ph::EnB => (0.12, 5.0),
        Ph::EnT => (0.62, 6.0),
        Ph::EnD => (0.85, 6.0),
        Ph::EnK => (0.58, 9.0),
        Ph::EnG => (0.88, 9.0),
        _ => (0.0, 0.0),
    }
}

/// A vowel is front for a velar beside it from this F2 up: between the
/// vowels K80 and Z76 call front and the others (the men's ɛ has 1799 Hz in
/// H95, ʌ 1200, ɑ 1333, ɝ 1379).
const FRONT_VOWEL_F2: f32 = 1600.0;

const ASPIRATION: f32 = 0.24;
const H_ASPIRATION: f32 = 0.32;
const VOICE_BAR: f32 = 0.34;
const INITIAL_VOICE_BAR: f32 = 0.22;
/// The voice of a closed mouth has "significant energy only at the first and
/// second harmonics" (K80 p. 978, of the voice bars of b, d, g): the
/// steepest source this synthesizer makes but for 10 dB (its tilt is counted
/// at 3 kHz).
const BAR_TILT: f32 = 30.0;

impl Realization for English {
    fn durations(&self, utt: &Utterance, speed: f32) -> Vec<f32> {
        let place = places(utt);
        let mut ms: Vec<f32> = self.rule_durations(utt, &place).into_iter().map(|ms| ms / speed).collect();
        // K79 counts the breath after p, t, k as time of the sound after
        // them (and gives that sound 25 ms for it, rule 11); here the stop
        // carries its release, so the time moves to it: as far as half of a
        // vowel after it, and of an r, l, w or j all but `VOICED_REST`
        for i in 0..ms.len() {
            let release = if is_stop(utt.phones[i].ph) { self.release(utt, &place, i) } else { Release::None };
            if !matches!(release, Release::Aspirated(_)) {
                continue;
            }
            let time = Self::release_ms(release, speed);
            if let Some(next) = utt.after(i).filter(|next| is_sonorant(next.ph)) {
                // Never steal duration from a syllabic consonant nucleus
                // (Michael, bottle, pickle) so final -el/-le stays clearly audible.
                if !(is_liquid_or_glide(next.ph) && next.nucleus) {
                    let spare = if is_liquid_or_glide(next.ph) {
                        (ms[i + 1] - VOICED_REST / speed).max(0.0)
                    } else {
                        ms[i + 1] * 0.5
                    };
                    ms[i + 1] -= spare.min(time);
                }
            }
            ms[i] += time;
        }
        ms
    }

    fn segments(&self, utt: &Utterance, i: usize, ms: f32, speed: f32, out: &mut Vec<Sound>) {
        let place = places(utt);
        let phones = &utt.phones;
        let phone = &phones[i];
        let ph = phone.ph;
        let at = &place[i];
        let previous = utt.before(i).map(|previous| previous.ph);
        let next = utt.after(i).map(|next| next.ph);
        let next_is_vowel = next.is_some_and(Ph::is_vowel);
        let row = ph.def();
        let voiced_before = previous.is_some_and(is_voiced);
        // The voice of a closed b, d, g or of the closure of j lasts between
        // two voiced sounds; before a pause or a voiceless sound it dies in
        // the closure ("voiced stops do not typically display periodicity
        // during closure except in intervocalic environments", CP07 p. 343;
        // the voicing "is often very weak or even undetectable", RO04
        // p. 240; nothing read for American English: the same, provisional)
        let bar_end = if next.is_some_and(is_voiced) { 0.4 } else { 0.0 };

        match row.cls {
            PhClass::Vowel => {
                let mut vowel = acoustics::vowel(ph, self.accent);
                // The schwa that ends a word is opener in Australian English
                if ph == Ph::EnSchwa && self.accent == Accent::Au && at.word_final && at.phrase_final {
                    vowel.start = FINAL_SCHWA_AU;
                }
                let exclaimed = utt.kind == ClauseKind::Exclamation;
                let av = (row.av * vowel_level(at.level) * if exclaimed { 1.06 } else { 1.0 }).min(1.0);
                let tilt = match at.level {
                    prominence::NONE if ph == Ph::EnSchwa => 2.2,
                    prominence::NONE => 1.8,
                    prominence::SECONDARY => 0.6,
                    _ if exclaimed => -1.0,
                    _ => 0.0,
                };
                // Natural intrinsic vowel pitch (high vowels slightly higher,
                // open vowels slightly lower), matching the Croatian engine.
                let f0_shift = match ph {
                    Ph::EnFleece | Ph::EnHappy | Ph::EnKit | Ph::EnGoose | Ph::EnFoot | Ph::EnNear | Ph::EnCure => 0.4,
                    Ph::EnTrap | Ph::EnPalm | Ph::EnLot | Ph::EnStrut | Ph::EnPrice | Ph::EnMouth => -0.3,
                    _ => 0.0,
                };
                let part = |ms: f32, f: [f32; 3]| Sound {
                    has_target: true,
                    av,
                    tilt,
                    f0_shift,
                    f: Some(f),
                    ..Sound::new(ph, Part::Plain, ms)
                };
                match (vowel.end, acoustics::steady_ends(ph, ms)) {
                    // A diphthong: its steady start, the glide, a line from
                    // the one end to the other, and its steady end (G68).
                    // The two parts of the glide have no target of their
                    // own: the builder draws a line through each, and they
                    // meet half way. A steady end too short to be one is the
                    // end of the glide
                    (Some(end), Some((steady_start, steady_end))) => {
                        let apart = steady_end >= 15.0 / speed.max(1.0);
                        let steady_end = if apart { steady_end } else { 0.0 };
                        let glide = ms - steady_start - steady_end;
                        // Before a pause the builder fades the second half of
                        // the last part, which here is a few milliseconds:
                        // the parts before it fade as one vowel would, from
                        // its middle on
                        let fade = self.levels().final_fade;
                        let level = |at: f32| {
                            if next.is_none() { 1.0 - fade * (2.0 * at / ms - 1.0).clamp(0.0, 1.0) } else { 1.0 }
                        };
                        let mut from = 0.0;
                        let mut push = |time: f32, f: [f32; 3], has_target: bool, last: bool| {
                            let here = level(from);
                            let then = if last { here } else { level(from + time) };
                            out.push(Sound { has_target, av: av * here, av_end: then / here, ..part(time, f) });
                            from += time;
                        };
                        push(steady_start, vowel.start, true, false);
                        push(glide / 2.0, vowel.start, false, false);
                        push(glide / 2.0, end, false, !apart);
                        if apart {
                            push(steady_end, end, true, true);
                        }
                    }
                    // Another vowel that moves: its two ends, each half of
                    // its time. The sources measured them at a fifth or a
                    // quarter and at three quarters or four fifths of the
                    // vowel, and that is where two halves reach their own
                    // formants
                    (Some(end), None) => {
                        out.push(part(ms / 2.0, vowel.start));
                        out.push(part(ms / 2.0, end));
                    }
                    (None, _) => out.push(part(ms, vowel.start)),
                }
            }

            PhClass::Glide | PhClass::Liquid => {
                // Syllabic dark l (Michael, bottle, little, people, apple):
                // realize as a clear open vocalic onset gliding into a resonant
                // dark lateral so final -el/-le is always clearly heard.
                if ph == Ph::EnL && phone.nucleus {
                    let onset_ms = (ms * 0.38).max(20.0 / speed.max(1.0));
                    let body_ms = (ms - onset_ms).max(20.0 / speed.max(1.0));
                    out.push(Sound {
                        has_target: true,
                        av: 0.86 * vowel_level(at.level),
                        tilt: 1.0,
                        f: Some([485.0, 1260.0, 2650.0]),
                        ..Sound::new(ph, Part::Plain, onset_ms)
                    });
                    out.push(Sound {
                        has_target: true,
                        av: 0.90 * vowel_level(at.level),
                        tilt: 0.5,
                        f: Some(DARK_L),
                        ..Sound::new(ph, Part::Plain, body_ms)
                    });
                    return;
                }
                // The dark l: before a consonant or a pause in every accent
                // (Roach 2004; Cox and Palethorpe 2007), and at the end of a
                // word before a vowel too in American and Australian English
                // (their descriptions; British English has the clear one
                // there)
                let dark =
                    ph == Ph::EnL && (!next_is_vowel || (at.word_final && self.accent != Accent::Gb)) && i > at.nucleus;
                // The r after a vowel, which only General American says
                let final_r = ph == Ph::EnR && !next_is_vowel && i > at.nucleus;
                let f = if dark {
                    Some(DARK_L)
                } else if final_r {
                    Some(FINAL_R)
                } else {
                    None
                };
                let av = if dark { 0.82 } else { row.av };
                out.push(Sound { has_target: true, av, f, ..Sound::new(ph, Part::Plain, ms) });
            }

            PhClass::Nasal => {
                let av = row.av * if phone.nucleus { 1.15 } else { 1.0 };
                out.push(Sound {
                    has_target: true,
                    abrupt: true,
                    av,
                    tilt: 3.5,
                    nasal: 1.0,
                    zero: super::phones::murmur_zero(ph),
                    ..Sound::new(ph, Part::Plain, ms)
                });
            }

            // The tap of water and ladder: brief crisp alveolar contact dip so
            // it stays clearly distinct from a vowel blur.
            PhClass::Tap => {
                out.push(Sound { av: 0.14, tilt: 14.0, ..Sound::new(ph, Part::Closure, ms) });
            }

            PhClass::Fricative if ph == Ph::EnH => {
                // h has the shape of the vowel after it, with audible cascade
                // aspiration plus subtle upper-formant breath turbulence.
                let av = if voiced_before && next.is_some_and(is_voiced) { 0.28 } else { 0.0 };
                out.push(Sound {
                    ah: H_ASPIRATION,
                    af: 0.12,
                    av,
                    tilt: 6.0,
                    noise: true,
                    ..Sound::new(ph, Part::Plain, ms)
                });
            }

            PhClass::Fricative => {
                let (af, av) = friction(ph);
                // Keep word-final voiced fricatives (/v/ in believe, have, of)
                // clearly audible rather than dropping half their voicing.
                let av = if voiced_before || next.is_some_and(is_voiced) { av } else { av * 0.75 };
                out.push(Sound { af, av, tilt: 6.0, noise: true, ..Sound::new(ph, Part::Plain, ms) });
            }

            PhClass::Affricate => {
                let voiced = ph == Ph::EnJh;
                // Keep affricate frication long and strong enough (at least
                // ~46 ms at 1x) so /dʒ/ in image, adjust, edge, widget is
                // unmistakably palatal rather than sounding like /d/.
                let min_fric = if voiced { 46.0 } else { 48.0 } / speed.max(1.0).sqrt();
                let share = if voiced { 0.58 } else { 0.54 };
                let friction_ms = (ms * share).max(min_fric).min(ms * 0.68);
                let closure_ms = (ms - friction_ms).max(16.0 / speed.max(1.0));
                let bar = if voiced { if voiced_before { VOICE_BAR } else { INITIAL_VOICE_BAR } } else { 0.0 };
                out.push(Sound {
                    av: bar,
                    av_end: bar_end,
                    tilt: BAR_TILT,
                    ..Sound::new(ph, Part::Closure, closure_ms)
                });
                out.push(Sound {
                    burst: if voiced { 0.56 } else { 0.58 },
                    av: if voiced { 0.34 } else { 0.0 },
                    tilt: 6.0,
                    noise: true,
                    ..Sound::new(ph, Part::Release, friction_ms)
                });
            }

            PhClass::Stop if ph == Ph::EnGlottal => {
                out.push(Sound::new(ph, Part::Closure, ms));
            }

            PhClass::Stop => {
                let release = self.release(utt, &place, i);
                let release_ms = Self::release_ms(release, speed).min(ms * 0.7);
                let voiced = is_voiced_stop(ph);
                // Voiced stops keep a brief pre-voicing bar initially too so
                // initial b, d, g (brown, bottle, dog, goat) are unmistakably
                // voiced and never confused with p, t, k.
                let bar = if voiced { if voiced_before { VOICE_BAR } else { INITIAL_VOICE_BAR } } else { 0.0 };
                let (level, decay) = burst(ph);
                let before_cluster_stop = next.is_some_and(|n| is_stop(n) || matches!(n, Ph::EnCh | Ph::EnJh))
                    || (self.accent == Accent::Au && at.word_final && next.is_some_and(Ph::is_obstruent));
                let level = if next.is_none() {
                    level * 0.55
                } else if before_cluster_stop {
                    level * 0.45
                } else {
                    level
                };
                let spectrum = self.burst_spectrum(utt, &place, i);
                match release {
                    Release::None => {
                        out.push(Sound {
                            av: bar,
                            av_end: bar_end,
                            tilt: BAR_TILT,
                            ..Sound::new(ph, Part::Closure, ms)
                        });
                    }
                    Release::Short(_) => {
                        let burst_ms = release_ms.max(5.0).min(ms * 0.5);
                        out.push(Sound {
                            av: bar,
                            av_end: bar_end,
                            tilt: BAR_TILT,
                            ..Sound::new(ph, Part::Closure, ms - burst_ms)
                        });
                        out.push(Sound {
                            av: if voiced && next.is_some_and(is_voiced) { 0.38 } else { 0.0 },
                            tilt: if voiced { 4.0 } else { 0.0 },
                            burst: level,
                            burst_decay: decay,
                            noise: true,
                            spectrum,
                            ..Sound::new(ph, Part::Release, burst_ms)
                        });
                    }
                    Release::Aspirated(_) => {
                        let burst_ms = (release_ms * burst_share(ph, next)).max(4.0).min(ms * 0.4);
                        let breath_ms = (release_ms - burst_ms).max(0.0);
                        out.push(Sound::new(ph, Part::Closure, (ms - burst_ms - breath_ms).max(1.0)));
                        out.push(Sound {
                            burst: level,
                            burst_decay: decay.max(burst_ms),
                            noise: true,
                            spectrum,
                            ..Sound::new(ph, Part::Release, burst_ms)
                        });
                        if breath_ms > 0.0 {
                            // In stop + liquid/glide clusters (quick, try, price,
                            // clean, play, Michael), shape the voiceless aspiration
                            // with the following sonorant's own tract formants so
                            // the devoiced /w, r, l, j/ phase is clearly audible.
                            let next_glide = phones
                                .get(i + 1)
                                .filter(|n| i < at.nucleus && !n.word_start && is_liquid_or_glide(n.ph));
                            if let Some(glide) = next_glide {
                                let gf = if glide.ph == Ph::EnL && glide.nucleus { DARK_L } else { glide.ph.def().f };
                                out.push(Sound {
                                    has_target: true,
                                    ah: ASPIRATION * 1.1,
                                    f: Some(gf),
                                    ..Sound::new(Ph::EnH, Part::Plain, breath_ms)
                                });
                            } else {
                                let ah = if next.is_none() { ASPIRATION * 0.55 } else { ASPIRATION };
                                out.push(Sound { ah, ..Sound::new(Ph::EnH, Part::Plain, breath_ms) });
                            }
                        }
                    }
                }
            }

            PhClass::Silence => out.push(Sound::new(ph, Part::Plain, ms)),
        }
    }

    /// The place of k, g and ŋ follows the vowel or sonorant: F2 by F94's
    /// velar locus lines (`phones::velar_onset()`), and F3 converges tightly
    /// toward F2 (the "velar pinch") so velar stops and nasals are clearly
    /// distinguished from bilabials and alveolars in every context.
    fn place(&self, ph: Ph, vowel: Option<[f32; 3]>) -> Option<[f32; 2]> {
        if !matches!(ph, Ph::EnK | Ph::EnG | Ph::EnNg) {
            return None;
        }
        let vf2 = vowel?[1];
        let f2 = super::phones::velar_onset(vf2);
        let f3 =
            if vf2 < FRONT_VOWEL_F2 { (f2 + 450.0).clamp(1850.0, 2400.0) } else { (f2 + 380.0).clamp(2450.0, 2850.0) };
        Some([f2, f3])
    }

    /// A consonant takes its colour from the sound it releases into (an onset
    /// liquid/glide in clusters like quick, clean, cream, Michael), otherwise
    /// from the sound that carries its own syllable.
    fn context(&self, utt: &Utterance, i: usize) -> Option<usize> {
        let place = places(utt);
        let at = place.get(i)?;
        if utt.phones[i].ph.is_vowel() {
            return None;
        }
        if is_stop(utt.phones[i].ph)
            && i < at.nucleus
            && utt.phones.get(i + 1).is_some_and(|n| !n.word_start && is_liquid_or_glide(n.ph))
        {
            return Some(i + 1);
        }
        let nucleus = at.nucleus;
        (nucleus != i).then_some(nucleus)
    }

    /// After the release F1 opens crisply (fastest for labials, slower for
    /// velars) so stops sound punchy rather than muffled.
    fn opening(&self, ph: Ph) -> (f32, f32) {
        match ph {
            Ph::EnP | Ph::EnB => (0.68, 12.0),
            Ph::EnK | Ph::EnG => (0.50, 24.0),
            _ => (0.60, 16.0),
        }
    }

    /// Clause-level envelope: warm natural declination and trailing softness
    /// matching the Croatian/Serbian/Slovenian voices.
    fn levels(&self) -> Levels {
        Levels {
            decline: 0.12,
            final_gain: 0.86,
            final_tilt: 2.6,
            final_fade: 0.56,
            affricate_attack: 1.15,
            voiceless_pitch: 0.8,
        }
    }

    fn closes_from_the_vowel(&self) -> bool {
        true
    }

    fn parts_vowels_of_words(&self) -> bool {
        true
    }

    /// Slightly wider than elsewhere, so that the points flow like the bumps
    /// of the Croatian melody.
    fn smoothing_ms(&self, speed: f32) -> f32 {
        (22.0 / speed.max(1.0)).max(11.0)
    }

    fn melody(&self, utt: &Utterance, syllables: &[Syllable], total_ms: f32, speed: f32) -> Vec<(f32, f32)> {
        melody(self, utt, syllables, total_ms, speed)
    }
}

// ---------------------------------------------------------------------------
// Melody
// ---------------------------------------------------------------------------
//
// Heights are semitones above the lowest pitch of the voice, the one a
// statement ends on, as the sources give them. The voice's own pitch (112 Hz
// for Michael) lies `BASE_ABOVE_LOW` above it: Patterson's eight readers from
// the south of England ended their sentences at 81.2 Hz on average (PAT Table
// A.1), 5.5 semitones under 112 Hz.
//
// What is measured, by accent:
//
// - **Southern British** (PAT Tables A.1 and A.3, eight men reading prose):
//   the first peak of a sentence 13.7 st above the low, later peaks 9.7, the
//   valleys between them 3.0 (the means of H-F, M-F and of H-F less H-L over
//   the eight English men of the table in semitones: 13.66, 9.75, 3.02). Statements fall (93.8 %), with falls before
//   the nucleus too (H*L, 45.8 %); questions have level peaks before it; a
//   yes/no question most often has a falling accent (72.2 %) and a rise at
//   its end (55.6 %): the fall-rise; a question with a statement's word
//   order rises from a low accent (88.9 %) (G04, GKC05: IViE, Cambridge). A
//   peak before the nucleus lies 19 ms before the end of the stressed vowel,
//   the nuclear one 10 to 38 ms after its beginning (LAD09). A clause inside
//   a sentence begins 3.5 to 3.9 st under the sentence's first peak and ends
//   2.4 to 3.9 st above the last low, with a fall-rise (L88).
// - **General American** (XX05 Table 1, eight speakers, short statements):
//   the peaks of the first, third and fifth word 10.9, 9.9 and 8.1 st above
//   the low, the lows before them 7.7, 6.8 and 5.6; the low 6.7 % into the
//   stressed syllable, the peak at 97 % of it in the first word, 91 % later,
//   62.5 % in the last word, and in the next syllable when the stressed one
//   is shorter than 200 ms. A longer sentence begins 0.51 st higher for every
//   second (YL14). Statements end H* L-L%; the fall takes about 200 ms (P81);
//   yes/no questions rise from a low accent, L* H-H%, in 79.8 % (H17);
//   wh-questions fall in 81 % (H10); a question with a statement's order is
//   H* H-H%; the items of a list L* H-; a clause that goes on mostly stays
//   high (H-L%) or ends low, and rarely rises (CS11); a name called after a
//   sentence and a tag are low with a small rise, L* L-H% (TOBI, PH90). A
//   question rises from about 80 to about 145 Hz where the statement ends at
//   72 (APL84 Fig. 1, read by eye): 1.8 and 12.1 st. Focus raises the peak by
//   2.8 st (XX05).
// - **General Australian**: the same tunes as American English (FGW). A
//   question is the high rise, H* H-H%, ending about 40 % (5.8 st) above the
//   accent (Halliday, in FGW); a statement that holds the floor rises from a
//   low accent, L* H-H%, almost as high (FGW, F05: dialogues). Nothing read
//   measures its range or the place of its peaks, nor rising statements in
//   reading: those heights are the mean of the two accents above, and the
//   rising statement is kept to one context (`tune::HIGH_RISE`). All
//   provisional.
//
// - **Exclamations** (every accent): the statement's tune with every peak
//   3.3 st higher and the lows where they are, and the vowel of the main
//   accent longer (LP84, CB18, RS20; see `EXCLAMATION_RISE`). What was
//   measured are "What a ...!" exclamations and renditions of growing
//   emphasis, not statements written with an exclamation mark.
//
// Unmeasured in everything read, and so provisional for every accent: the
// height of the rise at a comma, and how low a low accent is in British
// English.

/// The voice's own pitch above the low a statement ends on (st).
/// 5.0 st puts the clause-final low at ~84 Hz on Michael's 112 Hz base pitch
/// and centers conversational speech right around base_f0 (~110-115 Hz),
/// matching natural male speaking prosody (Eloquence/DECtalk/Croatian).
const BASE_ABOVE_LOW: f32 = 5.0;

/// The heights of an accent's melody (st above the low).
struct Heights {
    /// The first peak of a sentence, and of a clause that goes on one.
    first_peak: f32,
    resumed_peak: f32,
    /// Later peaks, from the first accent to the nucleus.
    peak_begin: f32,
    peak_end: f32,
    /// The lows between the peaks, under the line of the peaks.
    valley_under_peak: f32,
    /// ... or at a height of their own, where that is lower.
    valley_floor: f32,
    /// A low accent (L*).
    low_accent: f32,
    /// Where a rising question ends.
    question_end: f32,
}

fn heights(accent: Accent) -> Heights {
    let us = Heights {
        first_peak: 8.6,
        resumed_peak: 7.0,
        peak_begin: 7.8,
        peak_end: 6.2,
        valley_under_peak: 3.1,
        valley_floor: 4.5,
        low_accent: 1.5,
        question_end: 12.0,
    };
    let gb = Heights {
        first_peak: 11.4,
        resumed_peak: 8.0,
        peak_begin: 8.6,
        peak_end: 7.0,
        valley_under_peak: 3.4,
        valley_floor: 3.5,
        low_accent: 1.8,
        question_end: 7.8,
    };
    match accent {
        Accent::Us => us,
        Accent::Gb => gb,
        Accent::Au => Heights {
            first_peak: 9.6,
            resumed_peak: 7.5,
            peak_begin: 8.2,
            peak_end: 6.5,
            valley_under_peak: 3.0,
            valley_floor: 4.2,
            low_accent: 1.8,
            question_end: 0.0,
        },
    }
}

/// Whether Australian English says a statement that goes on with the high
/// rising tune (`text::mark_clauses()` has the context). The sources read
/// count it in dialogues only (F05, FGW); for reading aloud it is a choice,
/// and a question for native listeners.
pub(super) const AUSTRALIAN_RISING_STATEMENTS: bool = true;

/// The rise of the Australian high rise above its accent: clear and lively.
const HIGH_RISE: f32 = 5.4;
/// The raised peak of a focus (XX05).
const FOCUS_RISE: f32 = 2.6;
/// The raised peaks of an exclamation: energetic and clearly lifted like
/// Croatian/Serbian/Slovenian exclamations.
const EXCLAMATION_RISE: f32 = 4.5;
/// Register lift for valleys and opening syllables in an exclamation so the
/// whole clause sounds excited rather than dropping into statement valleys.
const EXCLAMATION_VALLEY_LIFT: f32 = 1.6;
/// Extra opening lift on a wh-question word (How, What, Where, When, Who, Why)
/// so wh-questions clearly sound inquisitive rather than flat statements.
const WH_QUESTION_LIFT: f32 = 2.4;
/// The voice a last syllable needs for a fall and a rise after it (ms): two
/// movements of some 4 st at the speed a voice moves (Xu and Sun 2002, in
/// XX05 p. 174: 4.4 st at 35.4 st/s, 124 ms each) do not fit in less, at
/// whatever rate.
const FALL_RISE_ROOM: f32 = 180.0;

/// What happens from the nucleus to the end of the clause.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Ending {
    /// A high accent and a fall to the low: H* L-L%.
    Fall,
    /// A high accent, and the pitch stays there: H* H-L%.
    Plateau,
    /// A fall and a small rise at the end, to a height: H*L H%, H* L-H%.
    FallRise(f32),
    /// A low accent and a rise to a height: L* H-H%, L* H-, L* L-H%.
    LowRise(f32),
    /// A high accent and a rise above it, to a height: H* H-H%.
    HighRise(f32),
    /// No movement of its own: the clause goes on after a short pause.
    None,
}

fn ending(accent: Accent, utt: &Utterance, h: &Heights, top: f32, short_wh: bool) -> Ending {
    if utt.minor_break {
        return Ending::None;
    }
    match (utt.tune, utt.kind, accent) {
        // A tag (isn't it?) and a name called after the sentence: low, with a
        // small rise (TOBI; the heights provisional)
        (tune::TAG, _, _) => Ending::LowRise(h.low_accent + 2.7),
        (tune::VOCATIVE, _, _) => Ending::LowRise(h.low_accent + 1.7),
        (tune::FALL, _, _) => Ending::Fall,
        // The Australian statement that holds the floor
        (tune::HIGH_RISE, _, Accent::Au) => Ending::LowRise(top + HIGH_RISE - 0.5),
        // The items of a list: American L* H- (TOBI); British uses a clear
        // continuation fall-rise so fast list items never sink into a statement fall.
        (tune::LIST_ITEM, _, Accent::Us) => Ending::LowRise(top - 0.5),
        (tune::LIST_ITEM, _, Accent::Gb) => Ending::FallRise(5.8),
        (tune::DECLARATIVE_QUESTION, _, Accent::Us) => Ending::HighRise(h.question_end),
        (tune::DECLARATIVE_QUESTION, _, Accent::Gb) => Ending::LowRise(h.peak_end + 1.0),
        (tune::DECLARATIVE_QUESTION, _, Accent::Au) => Ending::HighRise(top + HIGH_RISE),
        // Short conversational wh-questions ("How are you?", "Who are you?",
        // "Where are you?", "What's your name?", "Why?") take a warm rising
        // question contour instead of crashing to a flat statement low, while
        // longer information-seeking wh-questions ("When did you finish the
        // report?") keep the classic English falling contour.
        (tune::PLAIN, ClauseKind::WhQuestion, Accent::Us) if short_wh => Ending::FallRise(10.6),
        (tune::PLAIN, ClauseKind::WhQuestion, Accent::Gb) if short_wh => Ending::FallRise(8.4),
        (tune::PLAIN, ClauseKind::WhQuestion, Accent::Au) if short_wh => Ending::FallRise(11.0),
        (_, ClauseKind::YesNoQuestion, Accent::Us) => Ending::LowRise(h.question_end),
        (_, ClauseKind::YesNoQuestion, Accent::Gb) => Ending::FallRise(h.question_end),
        (_, ClauseKind::YesNoQuestion, Accent::Au) => Ending::HighRise(top + HIGH_RISE),
        (_, ClauseKind::Continuation, Accent::Us) => Ending::Plateau,
        // British: clear continuation fall-rise
        (_, ClauseKind::Continuation, Accent::Gb) => Ending::FallRise(5.0),
        // Australian: gentle continuation rise
        (_, ClauseKind::Continuation, Accent::Au) => Ending::FallRise(5.0),
        _ => Ending::Fall,
    }
}

/// The times of the syllables: where each begins and ends, by the durations
/// of the phones, set against the times the builder gives of their nuclei.
///
/// The third time is where the syllable's voice ends: the end of its vowel
/// and of the sonorants after it. The measurements that place a peak at a
/// share of the syllable were made on syllables of sonorants alone (XX05),
/// so the share is taken of this stretch: at nine tenths of "asked" there is
/// no voice to carry a peak.
fn syllable_spans(own: &English, utt: &Utterance, syllables: &[Syllable], speed: f32) -> Vec<(f32, f32, f32)> {
    let ms = own.durations(utt, speed);
    let mut spans = vec![(f32::MAX, f32::MIN, f32::MIN); syllables.len()];
    let mut nucleus_start = vec![-1.0f32; syllables.len()];
    let mut voiced = vec![false; syllables.len()];
    let mut t = 0.0;
    for (phone, ms) in utt.phones.iter().zip(&ms) {
        if phone.word_pause {
            t += utt.word_pause_ms as f32;
        }
        if let Some(span) = usize::try_from(phone.syllable).ok().and_then(|s| spans.get_mut(s)) {
            span.0 = span.0.min(t);
            span.1 = span.1.max(t + ms);
            let s = phone.syllable as usize;
            if phone.nucleus && nucleus_start[s] < 0.0 {
                nucleus_start[s] = t;
                voiced[s] = true;
            }
            if voiced[s] && (phone.nucleus || is_sonorant(phone.ph)) {
                span.2 = t + ms;
            } else if nucleus_start[s] >= 0.0 {
                voiced[s] = false;
            }
        }
        t += ms;
    }
    // The builder's clock and this one differ by what stands before the
    // first sound
    let shift = syllables
        .iter()
        .zip(&nucleus_start)
        .find(|(syllable, start)| syllable.t0 >= 0.0 && **start >= 0.0)
        .map_or(0.0, |(syllable, start)| syllable.t0 - start);
    for (span, syllable) in spans.iter_mut().zip(syllables) {
        if span.0 > span.1 {
            *span = (syllable.t0, syllable.t1, syllable.t1);
        } else {
            let voice_end = if span.2 > span.0 { span.2 } else { span.1 };
            *span = (span.0 + shift, span.1 + shift, voice_end + shift);
        }
    }
    spans
}

fn melody(own: &English, utt: &Utterance, syllables: &[Syllable], total_ms: f32, speed: f32) -> Vec<(f32, f32)> {
    let accent = own.accent;
    let h = heights(accent);
    let timed: Vec<usize> = (0..syllables.len()).filter(|&s| syllables[s].t0 >= 0.0).collect();
    let flat = |st: f32| vec![(0.0, st - BASE_ABOVE_LOW), (total_ms.max(1.0), st - BASE_ABOVE_LOW)];
    if timed.is_empty() {
        return flat(BASE_ABOVE_LOW);
    }
    let spans = syllable_spans(own, utt, syllables, speed);
    // Times given in ms by the sources shorten with the sounds
    let pace = 1.0 / speed.max(0.5);
    let last_syllable = *timed.last().unwrap_or(&0);

    // The accents: every syllable that carries one, the last of them the
    // nucleus
    let accents: Vec<usize> = timed
        .iter()
        .copied()
        .filter(|&s| syllables[s].stressed && syllables[s].prominence >= prominence::ACCENTED)
        .collect();
    let nucleus = accents.iter().copied().rfind(|&s| syllables[s].prominence >= prominence::NUCLEUS);
    let question = matches!(utt.kind, ClauseKind::YesNoQuestion | ClauseKind::WhQuestion);

    // The line of the peaks: the first one, and the later ones from the
    // first accent to the nucleus
    let first_time = accents.first().map_or(0.0, |&s| syllables[s].t0);
    let last_time = nucleus.or(accents.last().copied()).map_or(total_ms, |s| syllables[s].t0);
    let longer = if accent == Accent::Us { 0.51 * (total_ms / 1000.0 - 1.5).clamp(0.0, 2.5) } else { 0.0 };
    let top = |t: f32| {
        let x =
            if last_time > first_time { ((t - first_time) / (last_time - first_time)).clamp(0.0, 1.0) } else { 0.5 };
        h.peak_begin + (h.peak_end - h.peak_begin) * x
    };
    // An exclamation: every peak higher and the baseline gently elevated so the
    // whole utterance sounds animated and bright, matching Croatian/Slovenian
    // exclamations while still ending warmly at the statement low.
    let exclaimed = utt.kind == ClauseKind::Exclamation;
    let lift = if exclaimed { EXCLAMATION_RISE } else { 0.0 };
    let valley_lift = if exclaimed { EXCLAMATION_VALLEY_LIFT } else { 0.0 };
    let valley = |t: f32| (top(t) - h.valley_under_peak).min(h.valley_floor) + valley_lift;
    let wh_lift = if utt.kind == ClauseKind::WhQuestion { WH_QUESTION_LIFT } else { 0.0 };
    let first_peak =
        lift + wh_lift + if utt.sentence_initial && !utt.continued { h.first_peak + longer } else { h.resumed_peak };

    let mut points: Vec<(f32, f32)> = Vec::new();
    let push = |points: &mut Vec<(f32, f32)>, t: f32, st: f32| {
        let t = t.clamp(0.0, total_ms.max(1.0));
        let t = points.last().map_or(t, |&(before, _)| t.max(before + 1.0));
        points.push((t, st));
    };
    // Start sentence-initial clauses with a subtle lifted onset (like Croatian's
    // sentence_onset) so opening unstressed words ("This is a...", "You...",
    // "Are you...") glide naturally instead of sitting on a dead-flat shelf.
    let first_accent_begin = accents.first().map_or(total_ms, |&s| spans[s].0);
    let onset_boost = if exclaimed {
        1.4
    } else if utt.sentence_initial && !utt.continued && first_accent_begin > 60.0 * pace {
        1.2
    } else {
        0.0
    };
    push(&mut points, 0.0, (valley(0.0) + onset_boost).max(3.6));

    let prenuclear: Vec<usize> = accents.iter().copied().filter(|&s| Some(s) != nucleus).collect();
    for (k, &s) in prenuclear.iter().enumerate() {
        let syllable = &syllables[s];
        let (begin, _, voice_end) = spans[s];
        let length = (voice_end - begin).max(1.0);
        let peak = if k == 0 { first_peak } else { top(syllable.t0) + lift };
        let next_syllable = timed.iter().copied().find(|&other| other > s);
        let next_accent_begin =
            accents.iter().copied().find(|&other| other > s).map_or(total_ms, |other| spans[other].0);
        match accent {
            Accent::Us => {
                // Keep prenuclear peaks anchored inside the stressed syllable
                // so phrases flow smoothly without lagging onto unstressed words.
                push(&mut points, begin + 0.08 * length, valley(begin).min(peak - 1.6));
                let share = if k == 0 { 0.80 } else { 0.76 };
                let peak_t = begin + share * length;
                push(&mut points, peak_t, peak);
                // Smooth post-peak sag across unstressed words between accents
                // so widely-spaced peaks sound like natural waves, not ramps.
                if next_accent_begin - peak_t > 160.0 * pace {
                    let sag_t = (peak_t + 110.0 * pace).min(next_accent_begin - 25.0 * pace);
                    push(&mut points, sag_t, valley(sag_t) + 0.4);
                }
            }
            Accent::Gb => {
                // The rise begins with the syllable; the peak just before
                // the end of its vowel; a fall after it in a statement (H*L),
                // none in a question (H*)
                if !question || k == 0 {
                    push(&mut points, begin + 1.0 * pace, valley(begin));
                }
                push(&mut points, (syllable.t1 - 19.0 * pace).max(syllable.t0 + 1.0), peak);
                if !question {
                    let low_at = next_syllable.map_or(syllable.t1 + 120.0 * pace, |next| spans[next].1);
                    if low_at < next_accent_begin {
                        push(&mut points, low_at, valley(low_at));
                    }
                }
            }
            Accent::Au => {
                // Smooth Australian wave contour between US and GB.
                push(&mut points, begin + 0.04 * length, valley(begin).min(peak - 1.5));
                push(&mut points, syllable.t1, peak);
                if next_accent_begin - syllable.t1 > 160.0 * pace {
                    let sag_t = (syllable.t1 + 110.0 * pace).min(next_accent_begin - 25.0 * pace);
                    push(&mut points, sag_t, valley(sag_t) + 0.4);
                }
            }
        }
    }

    let Some(s) = nucleus else {
        // No nucleus: a part before a short pause, or a clause of weak words.
        // The pitch goes on at the height of the lows
        push(&mut points, total_ms, valley(total_ms));
        return finish(points, total_ms);
    };
    let syllable = &syllables[s];
    let (begin, _, voice_end) = spans[s];
    let length = (voice_end - begin).max(1.0);
    let is_last = s == last_syllable;
    let only = prenuclear.is_empty();
    let focused = syllable.prominence >= prominence::FOCUS;
    let words = utt.phones.last().map_or(0, |phone| usize::from(phone.word) + 1);
    let nucleus_word = usize::try_from(syllable.word).unwrap_or(0);
    let short_wh = utt.kind == ClauseKind::WhQuestion
        && utt.tune == tune::PLAIN
        && (words <= 4 || (words <= 5 && nucleus_word + 1 < words));
    let mut peak = if only && (focused || exclaimed || utt.kind == ClauseKind::WhQuestion) {
        first_peak.max(top(syllable.t0) + lift)
    } else if only && utt.sentence_initial && !utt.continued {
        (first_peak + top(syllable.t0) + lift) / 2.0
    } else {
        top(syllable.t0) + lift
    };
    if focused {
        peak += FOCUS_RISE;
    }
    let ending = ending(accent, utt, &h, peak, short_wh);
    // The low the pitch falls to after the nucleus, before the last low of
    // the sentence (1.0 st above the floor so final falls arrive warmly).
    let low = 1.0;

    // Where the voice of the clause ends: a movement of the pitch is done by
    // then, since nothing carries it through a voiceless end. On a short
    // last syllable the movement is made faster and whole, not cut off:
    // Southern British English "compresses" (G04, GP02 Figure 4: Cambridge);
    // for the other two accents nothing was read, and they do the same
    // (provisional).
    let voice_stop = spans[last_syllable].2.clamp(1.0, (total_ms - 1.0).max(1.0));
    // A fall in the last syllable arrives a little before the voice ends, so
    // that its low is heard
    let fall_done = voice_stop - (0.25 * (voice_stop - syllable.t0)).clamp(0.0, 25.0);
    let fall_time = match accent {
        Accent::Us => 160.0,
        Accent::Gb => 120.0,
        Accent::Au => 155.0,
    } * pace;

    // Where the peak of the nucleus lies
    let falls = matches!(ending, Ending::Fall | Ending::FallRise(_));
    let peak_at = match accent {
        Accent::Us => {
            if is_last {
                begin + 0.625 * length
            } else if falls {
                // On a non-final falling nucleus (e.g. "finished.", "settings."),
                // place the peak inside the stressed syllable so the fall
                // completes warmly before voicing ends.
                syllable.t1.min(fall_done - fall_time * 0.7).max(begin + 0.55 * length)
            } else if length < 200.0 * pace {
                begin + 1.2 * length
            } else {
                begin + 0.908 * length
            }
        }
        Accent::Gb => syllable.t0 + if is_last { 18.0 } else { 32.0 } * pace,
        Accent::Au => syllable.t0 + 0.4 * (syllable.t1 - syllable.t0),
    };
    // In the last syllable a falling peak comes early enough for its fall
    let peak_at = if is_last && falls { peak_at.min(fall_done - fall_time).max(begin) } else { peak_at };
    // ... and when the fall after it is done
    let fall_end = match accent {
        Accent::Gb => syllable.t1.max(peak_at + fall_time),
        _ => peak_at + fall_time,
    }
    .min(if is_last { fall_done } else { total_ms - 1.0 });
    // A rise at the end takes the last syllable, or the last third of what
    // is left after the nucleus
    let rise_from = |after: f32| {
        if is_last {
            after.max(syllable.t1 - 0.35 * (syllable.t1 - syllable.t0))
        } else {
            after.max(spans[last_syllable].0)
        }
        .min(total_ms - 2.0)
    };
    // Reach the top of a final rise slightly before voicing stops so zero-lag
    // smoothing never clips the top off a question rise.
    let rise_top = (voice_stop - 12.0 * pace).max(syllable.t0 + 2.0);

    // Where the rise to the peak begins: at the place the accent's sources
    // give, or earlier where the rise would be faster than a voice rises, d
    // semitones at 10.8 + 5.6 d st/s at the most (Xu and Sun 2002, as XX05
    // p. 174 quotes them). The early peak of a British nucleus is reached by
    // a rise through the syllable before it.
    let rise_at = |at: f32, from: f32| {
        let d = (peak - from).max(0.0);
        at.min(peak_at - 1000.0 * d / (10.8 + 5.6 * d))
    };
    let before = valley(begin).min(peak - 1.8);

    match ending {
        Ending::Fall => {
            if !only || accent != Accent::Gb {
                push(&mut points, rise_at(begin + 0.067 * length, before), before);
            } else {
                push(&mut points, rise_at(begin, valley(begin)), valley(begin));
            }
            push(&mut points, peak_at, peak);
            push(&mut points, fall_end, low);
            push(&mut points, total_ms, 0.0);
        }
        Ending::Plateau => {
            push(&mut points, rise_at(begin + 0.067 * length, before), before);
            push(&mut points, peak_at, peak);
            push(&mut points, total_ms, peak - 0.8);
        }
        Ending::FallRise(to) => {
            let short = is_last && voice_stop - syllable.t0 < FALL_RISE_ROOM;
            // On a question fall-rise ("How are you?", GB "Are you ready?"),
            // dip warmly into mid-low range instead of crashing to 85 Hz so
            // the voice sounds friendly and sweeps cleanly up to `to`.
            let dip_low = if short_wh {
                3.4
            } else if utt.kind == ClauseKind::YesNoQuestion {
                2.4
            } else if utt.kind == ClauseKind::Continuation {
                2.6
            } else {
                low
            };
            if short && question {
                // No room for both a fall and a rise on a short final syllable:
                // dip gently at the start of the vowel and sweep cleanly up.
                if only && syllable.t0 >= 90.0 * pace && points.len() == 1 {
                    points[0].1 = (valley(0.0) + 1.8).max(5.5);
                }
                push(&mut points, syllable.t0, h.low_accent + 0.4);
                push(&mut points, syllable.t0 + 0.28 * (voice_stop - syllable.t0), h.low_accent + 0.4);
                push(&mut points, rise_top, to);
                push(&mut points, total_ms, to);
            } else {
                push(&mut points, rise_at(begin, valley(begin).min(peak - 1.4)), valley(begin).min(peak - 1.4));
                push(&mut points, peak_at, peak);
                if short {
                    // A clause that goes on keeps its accent and falls no
                    // further than where the rise would have ended: a fall that
                    // is not finished (provisional)
                    push(&mut points, voice_stop, to);
                    push(&mut points, total_ms, to);
                } else if is_last {
                    // The whole movement in one syllable: the fall takes the
                    // voice up to its last 40%, the rise sweeps through the rest
                    let turn = voice_stop - 0.40 * (voice_stop - syllable.t0);
                    push(&mut points, turn.max(peak_at + 1.0), dip_low);
                    push(&mut points, rise_top.max(turn + 2.0), to);
                    push(&mut points, total_ms, to);
                } else {
                    // Leave room for the final rise even on short words at fast
                    // rates so the turn happens before the last syllable ends.
                    let turn = fall_end.min(peak_at + 0.55 * (voice_stop - peak_at).max(4.0));
                    let from = rise_from(turn).min(rise_top - 4.0);
                    push(&mut points, turn.min(from), dip_low);
                    if !question && from > turn + 10.0 * pace {
                        push(&mut points, from, dip_low);
                    }
                    push(&mut points, rise_top.max(from + 2.0), to);
                    push(&mut points, total_ms, to);
                }
            }
        }
        Ending::LowRise(to) => {
            // On a yes/no question with opening words before the nucleus
            // ("Are you ready?", "Is it working?"), start in lively mid-high
            // conversational pitch and glide smoothly down into the nuclear
            // dip instead of flatlining at ~93 Hz across the whole start.
            if only && points.len() == 1 {
                if utt.kind == ClauseKind::YesNoQuestion && syllable.t0 >= 90.0 * pace {
                    points[0].1 = h.peak_end + 0.4;
                    push(&mut points, 0.55 * syllable.t0, h.peak_end - 1.2);
                } else {
                    points[0].1 = h.low_accent + 0.6;
                }
            }
            let dip = if utt.kind == ClauseKind::YesNoQuestion { h.low_accent + 0.5 } else { h.low_accent };
            push(&mut points, syllable.t0, dip);
            let from = if is_last {
                syllable.t0 + 0.35 * (voice_stop - syllable.t0)
            } else if utt.kind == ClauseKind::YesNoQuestion {
                syllable.t0 + 0.60 * (syllable.t1 - syllable.t0)
            } else {
                syllable.t1
            };
            push(&mut points, from, dip);
            if accent == Accent::Us && to > 8.0 && !is_last {
                // "a high plateau followed by an additional rise at the very
                // end" (PH90 p. 280)
                push(&mut points, (rise_top - 65.0 * pace).max(from + 4.0), to - 2.0);
            }
            push(&mut points, rise_top.max(from + 4.0), to);
            push(&mut points, total_ms, to);
        }
        Ending::HighRise(to) => {
            if only && utt.kind == ClauseKind::YesNoQuestion && syllable.t0 >= 90.0 * pace && points.len() == 1 {
                points[0].1 = (valley(0.0) + 1.4).max(5.5);
            }
            push(&mut points, rise_at(begin + 0.067 * length, before), before);
            push(&mut points, peak_at, peak);
            push(&mut points, rise_top.max(peak_at + 4.0), to.max(peak + 1.0));
            push(&mut points, total_ms, to.max(peak + 1.0));
        }
        Ending::None => {
            push(&mut points, peak_at, peak);
            push(&mut points, total_ms, valley(total_ms));
        }
    }
    finish(points, total_ms)
}

/// The points around the voice's own pitch.
fn finish(mut points: Vec<(f32, f32)>, total_ms: f32) -> Vec<(f32, f32)> {
    for point in &mut points {
        point.0 = point.0.min(total_ms.max(1.0));
        point.1 -= BASE_ABOVE_LOW;
    }
    points
}
