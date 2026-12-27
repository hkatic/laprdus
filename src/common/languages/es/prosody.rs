//! The melody of Spanish clauses, as points in semitones around the voice's
//! own pitch. The speaker's range (`FormantVoice::pitch_range`) and the user's
//! inflection level are applied by the builder.
//!
//! Sources, for Mexican Spanish unless said: **Hualde & Prieto 2015**
//! ("Intonational variation in Spanish") and **Mendoza** (Borealis 12/1,
//! Table 3) for the shapes (statement: rising accents with the peak after the
//! stressed syllable, L+>H*, then a low fall, L* L%; yes-no question: low
//! accent and a high rise; question word: high on it, then down); **Prieto &
//! Shih 1995** (declaratives of Mexico City) for the rise of 170-203 ms, the
//! downstep of 0.78-0.89 and the fall to the bottom of the range. The heights
//! in semitones for an exclamation and a comma are provisional, and so is the
//! share of the light words.
//!
//! The heights of the peaks and lows, and the high held until shortly before
//! the next accent, are measured on 168 read sentences of Colombian, Peruvian
//! and Venezuelan men (OpenSLR 72, 73 and 75, Guevara-Rukoz et al. 2020), in
//! semitones around each speaker's median: the lows before the accents lie
//! 3.7 under it and the peaks 5.2 over it in every region, where Mateo had 1.4
//! and 3.6. The voice's median stays where it was (section 7 of
//! `docs/spanish.md`).

use crate::prosody::intonation::Syllable;
use crate::prosody::{ClauseKind, Utterance};

/// The first peak of a statement over the voice's mid pitch, and the share of
/// it each later one keeps over the line of the valleys.
const FIRST_PEAK: f32 = 4.8;
const DOWNSTEP: f32 = 0.82;
/// The valleys before the accents: where they begin, and what they lose to
/// the end of the clause.
const VALLEY: f32 = -2.0;
const VALLEY_DECLINE: f32 = 1.6;
/// The bottom of a statement's last fall: 76-80 Hz for a man of about 110
/// (Prieto & Shih).
const BOTTOM: f32 = -5.5;
/// The rise of an accent before the last (ms at the normal rate).
const RISE_MS: f32 = 185.0;
/// What a light word (no, es, muy, the first stress of -mente) has of an
/// accent.
const LIGHT: f32 = 0.35;
/// The high of an accent before the last is held, at this share of its
/// height over the next low, until this long before the next accent, and falls
/// to that low there (the native sentences: the fall comes in the syllable
/// before the next stressed one, not right after the peak).
const HELD: f32 = 0.75;
const FALL_MS: f32 = 110.0;
/// Where a clause begins (as before the lows were measured: the start of a
/// clause is the voice's own).
const ONSET: f32 = -0.5;

struct Heights {
    first: f32,
    /// The pitch in the last stressed syllable, and at the end.
    last: f32,
    end: f32,
}

pub(super) fn melody(utt: &Utterance, syllables: &[Syllable], total_ms: f32, speed: f32) -> Vec<(f32, f32)> {
    let timed = |syllable: &&Syllable| syllable.t0 >= 0.0;
    let accents: Vec<(usize, &Syllable)> =
        syllables.iter().enumerate().filter(|(_, s)| timed(s) && s.stressed && s.prominence > 0).collect();
    let mut heights = match utt.kind {
        ClauseKind::Statement => Heights { first: FIRST_PEAK, last: -2.6, end: BOTTOM },
        // Wider, and the last accent rises before it falls.
        ClauseKind::Exclamation => Heights { first: 6.4, last: 3.4, end: BOTTOM },
        // The voice stays up at a comma.
        ClauseKind::Continuation => Heights { first: FIRST_PEAK, last: -0.6, end: 2.4 },
        // Low on the last accent, then up by 4-6 semitones (range 5-7).
        ClauseKind::YesNoQuestion => Heights { first: 5.0, last: -1.4, end: 4.8 },
        // High on the question word, then down by the end (range 5-6); the
        // end 3.0-4.2 semitones under the median in the three regions.
        ClauseKind::WhQuestion => Heights { first: 5.2, last: -1.2, end: -3.6 },
    };
    // A clause that goes on a sentence starts lower, and so does one after a
    // short pause.
    if !utt.sentence_initial || utt.continued {
        heights.first *= 0.8;
    }
    if utt.minor_break {
        heights.end = heights.last + 0.4 * (heights.end - heights.last);
    }
    let valley = |t: f32| VALLEY - VALLEY_DECLINE * t / total_ms.max(1.0);
    let Some((&(nuclear, last), earlier)) = accents.split_last() else {
        // Unstressed words alone: level, with the boundary.
        return vec![(0.0, 0.0), (total_ms * 0.5, ONSET - 0.3), (total_ms, heights.end.clamp(-2.5, 2.5))];
    };
    let mut points = vec![(0.0, ONSET)];
    let mut peak = heights.first;
    let mut strong = 0;
    for (k, &(index, syllable)) in earlier.iter().enumerate() {
        let light = syllable.prominence < 2;
        let focus = utt.focus_word >= 0 && syllable.word == utt.focus_word;
        // The peak lies after the stressed syllable unless the next accent is
        // there already; on a question word it lies in it.
        let room = earlier.get(k + 1).map_or(last.t0, |next| next.1.t0);
        let rise = RISE_MS / speed.max(0.25);
        let after = syllables.get(index + 1).filter(timed).map_or(syllable.t1, |next| 0.5 * (next.t0 + next.t1));
        let top =
            if focus { 0.4 * syllable.t0 + 0.6 * syllable.t1 } else { after.min(syllable.t0 + rise).max(syllable.t1) };
        let top = top.min(room - 5.0);
        let low = valley(syllable.t0);
        points.push((syllable.t0, low.max(if focus { 0.5 * peak } else { low })));
        let height = if light && !focus { low + LIGHT * (peak - low) } else { peak };
        points.push((top, height));
        let late = room - FALL_MS / speed.max(0.25);
        if (!light || focus) && late > top + 20.0 {
            points.push((late, low + HELD * (height - low)));
        }
        if !light || focus {
            strong += 1;
            peak = low + DOWNSTEP * (peak - low);
        }
    }
    // The last accent and the boundary.
    let middle = 0.5 * (last.t0 + last.t1);
    let final_syllable = nuclear + 1 == syllables.len();
    match utt.kind {
        ClauseKind::Statement | ClauseKind::WhQuestion if strong > 0 => {
            points.push((last.t0, 0.5 * (heights.last + valley(last.t0)).max(heights.last)));
            points.push((last.t1, heights.last));
        }
        ClauseKind::Statement | ClauseKind::WhQuestion => {
            // One accent alone has to carry the movement: it rises first.
            points.push((last.t0, 0.3 * heights.first));
            points.push((0.6 * last.t0 + 0.4 * last.t1, 0.85 * heights.first));
            if !final_syllable {
                points.push((last.t1, heights.last));
            }
        }
        ClauseKind::Exclamation => {
            points.push((last.t0, 0.5 * heights.last));
            points.push((middle, heights.last.max(if strong == 0 { heights.first } else { 0.0 })));
            if !final_syllable {
                points.push((last.t1 + 0.3 * (total_ms - last.t1), -2.0));
            }
        }
        ClauseKind::Continuation => {
            points.push((last.t0, heights.last));
            if !final_syllable {
                points.push((last.t1, 0.5 * heights.end));
            }
        }
        ClauseKind::YesNoQuestion => {
            points.push((last.t0, heights.last));
            // The rise begins when the low accent is over, in a last stressed
            // syllable inside it.
            points.push((if final_syllable { 0.7 * last.t0 + 0.3 * last.t1 } else { last.t1 }, heights.last));
        }
    }
    let end = syllables.iter().rfind(timed).map_or(total_ms, |syllable| syllable.t1);
    points.push((end.max(last.t0 + 1.0), heights.end));
    // Rising time, whatever the syllables leave.
    let mut now = f32::NEG_INFINITY;
    points.retain(|&(t, _)| {
        let later = t > now;
        now = now.max(t);
        later
    });
    points
}
