//! How the Spanish phones are rendered: durations, the segments of every
//! consonant and the levels.
//!
//! The formants and spectra are the rows of `phones.rs`. Sources here, next to
//! their values: **Pineda** (DIMEx100, Table 12: mean durations of Mexican
//! Spanish), **Williams** (1977, voice onset times of Peruvian men, as
//! Philologia Hispalensis 36/1, 2022, Table 3 gives them), **Avelino** (Mexico
//! City, JIPA: voice onset times, rhotics), **Schmeiser** (2020: the vowel
//! between a consonant and the tap). *Provisional* is what no source gave.

use super::prosody;
use crate::formant::phones::{Ph, PhClass, Phone};
use crate::formant::realization::{Levels, Part, Realization, Sound};
use crate::prosody::intonation::Syllable;
use crate::prosody::{ClauseKind, Utterance};

pub(super) struct Spanish;

/// One contact of the tongue tip at the normal rate: taps have one occlusion
/// of 20-30 ms (Avelino).
const TAP_CONTACT_MS: f32 = 22.0;
/// A trill has three at the normal rate, of about 16 ms with openings of 14
/// (77 ms in all, Pineda), and never fewer than two, or it would be a tap.
const TRILL_CONTACT_MS: f32 = 16.0;
const TRILL_OPENING_MS: f32 = 14.0;
/// No contact and no opening is shorter than these at any rate: the control
/// tracks are averaged over five frames of 2 ms, and a shorter one would not
/// be left in the sound.
const CONTACT_FLOOR_MS: f32 = 10.0;
/// The contact of a tap keeps more at fast rates: at 10 ms the dip of the
/// cluster tap (gratuito, brazo) had come up from 14 dB to 8 at rate 2.5,
/// where the l of gloria and blusa lies at 7, and the tap could be heard as
/// an l (section 7 of docs/spanish.md). Provisional.
const TAP_CONTACT_FLOOR_MS: f32 = 14.0;
const OPENING_FLOOR_MS: f32 = 10.0;

/// The vowel between a consonant and the tap (prado, brazo): 31 ms after a
/// voiced consonant, 22 after a voiceless one (Schmeiser).
const VOWEL_BEFORE_TAP_VOICED_MS: f32 = 31.0;
const VOWEL_BEFORE_TAP_VOICELESS_MS: f32 = 22.0;

/// After the release of k the breath is louder and the vowel comes in more
/// slowly than after p: between the burst and the voice 18 dB under the
/// vowel, and 15 ms from the onset of the voice to 3 dB under the vowel's top,
/// in ten native words before a and o (three Latin American men, Lingua
/// Libre; section 7 of docs/spanish.md). We had 24 dB and 10 ms, and p's 16 ms
/// already. Before e and i the same, unmeasured (provisional).
const K_ASPIRATION: f32 = 0.30;
/// Before a and o the burst of k lies 15 dB under the vowel, as in ten native
/// words that begin with ca or co (Lingua Libre; section 7 of
/// docs/spanish.md); at the row's level it was 2 dB over them. Before e, i and
/// [w] it has not been measured and keeps the row's level.
const K_BURST_BEFORE_A_O: f32 = 0.73;
/// The voice of the vowel after k rises from this share over this long.
const K_VOWEL_ONSET: f32 = 0.4;
const K_VOWEL_ONSET_MS: f32 = 14.0;

/// The friction of f over the first 40 % of it, as a share of the rest.
const F_ONSET_SHARE: f32 = 0.35;

/// The friction of s grows and dies away. In 310 hissing stretches of 168 read
/// sentences (OpenSLR 72, 73 and 75; Colombian, Peruvian and Venezuelan men)
/// it rises from 20 to 3 dB under its top in 26 ms and falls in 28; the level
/// stays within 13 dB of the vowel's where a vowel runs into the s, and dips
/// to 21 dB under it between the s and the vowel after it. Ours had risen and
/// fallen in 16 and 14 ms, the hiss at its top from edge to edge, with no dip
/// before the vowel (13 dB): a block of hiss, heard as too prominent. Now 28
/// and 28 ms, 15 dB and 22 dB, with the top where it was, and where the
/// Colombian s has it (section 7 of docs/spanish.md). The shares and steps
/// (smoothed into a ramp) are ours.
const S_RISE_SHARE: f32 = 0.3;
const S_FALL_SHARE: f32 = 0.3;
/// The friction over the three steps of the rise after a voiced sound. After
/// a pause or a voiceless consonant the s starts at its top: the native s at
/// the head of a word is twice as long as ours and 7 dB louder, and a rise on
/// ours left too little of it (a phoneme recognizer heard seda, silla, suma
/// with an s half as often). The voice of the vowel going on into the s, as
/// it does in the recordings, cost the s between vowels as well, and is left
/// out.
const S_RISE: [f32; 3] = [0.55, 0.75, 0.9];
const S_FALL: [f32; 3] = [0.8, 0.45, 0.22];

/// The silence of a voiceless closure nothing stands before: it is not heard,
/// and the word would only come late.
const INITIAL_SILENCE_MS: f32 = 14.0;

/// The rate law of the engine: durations shrink with the speed, and the
/// shortest more slowly.
fn at_rate(ms: f32, floor: f32, speed: f32) -> f32 {
    (ms / speed).max(if speed > 1.0 { floor / speed.sqrt() } else { floor })
}

/// The duration of a vowel (Pineda: unstressed, stressed).
fn vowel_ms(ph: Ph, stressed: bool) -> f32 {
    let (plain, strong) = match ph {
        Ph::EsA => (76.0, 89.0),
        Ph::EsE => (62.0, 74.0),
        Ph::EsI => (59.0, 81.0),
        Ph::EsO => (68.0, 72.0),
        _ => (56.0, 75.0),
    };
    if stressed { strong } else { plain }
}

/// Voice onset time of p, t, k (Williams, Peru).
fn voice_onset_ms(ph: Ph) -> f32 {
    match ph {
        Ph::EsP => 15.2,
        Ph::EsT => 16.2,
        _ => 29.7,
    }
}

/// How many contacts an r of `ms` has room for.
fn contacts(ms: f32) -> u32 {
    if ms >= 3.0 * CONTACT_FLOOR_MS + 2.0 * OPENING_FLOOR_MS { 3 } else { 2 }
}

fn is_voiceless(phone: Option<&Phone>) -> bool {
    phone.is_some_and(|phone| phone.ph.is_obstruent() && !phone.ph.def().voiced)
}

impl Realization for Spanish {
    fn durations(&self, utt: &Utterance, speed: f32) -> Vec<f32> {
        let phones = &utt.phones;
        let last_syllable = utt.syllable_count - 1;
        // Lengthening of the last syllable before a boundary (provisional; the
        // rise of a question needs its time).
        let final_stretch = match utt.kind {
            _ if utt.minor_break => 1.15,
            ClauseKind::YesNoQuestion | ClauseKind::Continuation => 1.45,
            _ => 1.35,
        };
        let mut durations: Vec<f32> = phones
            .iter()
            .enumerate()
            .map(|(i, phone)| {
                let def = phone.ph.def();
                let previous = i.checked_sub(1).map(|i| &phones[i]);
                let next = phones.get(i + 1);
                let last = i32::from(phone.syllable) == last_syllable;
                let mut ms = if phone.nucleus { vowel_ms(phone.ph, phone.stressed) } else { def.dur };
                if phone.nucleus {
                    if last {
                        ms *= final_stretch;
                    }
                    // Vowels of two words in contact are one syllable as a
                    // rule (synalepha: de España, la abuela); here they keep
                    // their quality and give up time (provisional).
                    let joins = |other: Option<&Phone>| {
                        other.is_some_and(|other| other.word != phone.word && other.ph.is_spanish_vowel())
                    };
                    if !phone.stressed && !last && (joins(next) || joins(previous)) {
                        let same = [previous, next].into_iter().flatten().any(|other| other.ph == phone.ph);
                        ms *= if same { 0.55 } else { 0.75 };
                    }
                } else if next.is_none() {
                    ms *= 1.2; // the last consonant of the phrase (provisional)
                }
                let floor = match phone.ph {
                    Ph::EsTrill => 2.0 * CONTACT_FLOOR_MS + OPENING_FLOOR_MS,
                    Ph::EsTap => CONTACT_FLOOR_MS + 4.0,
                    // The closure after friction is what tells st from s.
                    Ph::EsP | Ph::EsT | Ph::EsK if previous.is_some_and(|p| p.ph == Ph::EsS) => 44.0,
                    _ => def.min_dur,
                };
                // The floor of an r is one of the sound, not of the rate.
                if matches!(phone.ph, Ph::EsTrill | Ph::EsTap) {
                    (ms / speed).max(floor)
                } else {
                    at_rate(ms, floor, speed)
                }
            })
            .collect();
        // What a trill takes beyond its share at a fast rate comes from the
        // vowels beside it, so the tempo holds.
        for i in 0..phones.len() {
            let excess = durations[i] - phones[i].ph.def().dur / speed;
            if phones[i].ph != Ph::EsTrill || excess <= 0.0 {
                continue;
            }
            for beside in [i.checked_sub(1), Some(i + 1)].into_iter().flatten() {
                if phones.get(beside).is_some_and(|phone| phone.nucleus) {
                    durations[beside] = (durations[beside] - 0.5 * excess).max(0.8 * durations[beside]);
                }
            }
        }
        durations
    }

    #[allow(clippy::too_many_lines)]
    fn segments(&self, utt: &Utterance, i: usize, ms: f32, speed: f32, out: &mut Vec<Sound>) {
        let phone = &utt.phones[i];
        let ph = phone.ph;
        let def = ph.def();
        let previous = i.checked_sub(1).map(|i| &utt.phones[i]);
        let next = utt.phones.get(i + 1);
        let before_pause = next.is_none();
        let plain = |ms: f32| Sound::new(ph, Part::Plain, ms);
        match def.cls {
            PhClass::Vowel => {
                // Stress is duration, level and a flatter spectrum besides the
                // pitch (RAE/ASALE, Ortografía I.2.1.1; levels provisional), so
                // that it stays where the melody is switched off.
                let (level, tilt) = match (phone.stressed, phone.prominence) {
                    (true, 2) => (1.0, 0.0),
                    (true, _) => (0.95, 0.5),
                    (false, 0) => (0.82, 2.0),
                    (false, _) => (0.85, 1.5),
                };
                let after_k = previous.is_some_and(|previous| previous.ph == Ph::EsK);
                let onset = if after_k { at_rate(K_VOWEL_ONSET_MS, 6.0, speed).min(0.4 * ms) } else { 0.0 };
                if onset > 0.0 {
                    // The breath of the release goes on while the voice comes
                    // in, so there is no gap between them.
                    let av = def.av * level * K_VOWEL_ONSET;
                    let ah = K_ASPIRATION;
                    out.push(Sound { has_target: true, av, ah, tilt, av_end: 1.0 / K_VOWEL_ONSET, ..plain(onset) });
                }
                out.push(Sound { has_target: true, av: def.av * level, tilt, ..plain(ms - onset) });
            }

            PhClass::Glide | PhClass::Liquid => {
                // An approximant, a glide or l: formants of its own and a dip
                // of the voice, deeper where the vowel after it is stressed
                // (Avelino: no closure and no burst).
                let approximant = matches!(ph, Ph::EsBh | Ph::EsDh | Ph::EsGh | Ph::EsYe);
                let weak = approximant && before_pause;
                let av = if !approximant {
                    def.av
                } else if weak {
                    0.6 * def.av
                } else if phone.stressed {
                    def.av
                } else {
                    1.15 * def.av
                };
                out.push(Sound {
                    has_target: true,
                    av,
                    af: def.af,
                    noise: def.af > 0.0,
                    tilt: if approximant { 6.0 } else { 1.5 },
                    av_end: if before_pause { 0.5 } else { 1.0 },
                    ..plain(ms)
                });
            }

            PhClass::Nasal => {
                out.push(Sound { has_target: true, abrupt: true, av: def.av, nasal: 1.0, tilt: 1.0, ..plain(ms) });
            }

            PhClass::Tap => rhotic(phone, previous, next, ms, speed, out),

            PhClass::Stop if def.voiced => {
                // Voiced through the closure. At the head of a phrase the bar
                // is as long as the voicing lead: b 65, d 84, g 73 ms (Avelino).
                let release = at_rate(12.0, 6.0, speed).min(0.4 * ms);
                let lead = match ph {
                    Ph::EsB => 65.0,
                    Ph::EsD => 84.0,
                    _ => 73.0,
                };
                let closure = if previous.is_none() { at_rate(lead, 30.0, speed) } else { (ms - release).max(12.0) };
                out.push(Sound {
                    av: if previous.is_none() { 0.9 } else { 0.7 },
                    tilt: 24.0,
                    f0_shift: -0.6,
                    b1: Some(200.0),
                    av_end: 0.6,
                    ..Sound::new(ph, Part::Closure, closure)
                });
                out.push(Sound {
                    av: 0.65,
                    tilt: 3.0,
                    f0_shift: -0.6,
                    burst: def.af,
                    burst_decay: if ph == Ph::EsG { 7.0 } else { 4.5 },
                    noise: true,
                    ..Sound::new(ph, Part::Release, release)
                });
            }

            PhClass::Stop => {
                // Voiceless and unaspirated: the burst, then the voice after
                // the onset time of the place.
                let coda = next.is_some_and(|next| {
                    next.ph.is_consonant() && next.ph.class() != PhClass::Tap && next.ph != Ph::EsL
                });
                let mut release = at_rate(voice_onset_ms(ph), 10.0, speed);
                if before_pause {
                    release *= 1.8; // the friction has no vowel to run into
                } else if coda {
                    release *= 0.8;
                }
                let mut closure = (ms - release).max(CONTACT_FLOOR_MS + 4.0);
                if previous.is_none() {
                    closure = closure.min(INITIAL_SILENCE_MS);
                }
                out.push(Sound { b1: Some(220.0), noise: true, ..Sound::new(ph, Part::Closure, closure) });
                let k_before_a_o = ph == Ph::EsK && next.is_some_and(|next| matches!(next.ph, Ph::EsA | Ph::EsO));
                out.push(Sound {
                    burst: def.af * if coda { 0.6 } else { 1.0 } * if k_before_a_o { K_BURST_BEFORE_A_O } else { 1.0 },
                    burst_decay: match ph {
                        Ph::EsK => 9.0,
                        _ if before_pause => 12.0,
                        Ph::EsT => 5.5,
                        _ => 4.5,
                    },
                    ah: if ph == Ph::EsK { K_ASPIRATION } else { 0.10 },
                    noise: true,
                    ..Sound::new(ph, Part::Release, release)
                });
            }

            PhClass::Affricate => {
                // ch: closure 50 and friction 65 ms; y after a pause, n or l:
                // 44 and 43 (Pineda), voiced throughout.
                let share = if def.voiced { 44.0 / 87.0 } else { 50.0 / 115.0 };
                let mut closure = (share * ms).max(CONTACT_FLOOR_MS + 2.0);
                let friction = (ms - closure).max(20.0);
                if previous.is_none() {
                    closure = if def.voiced {
                        closure.max(at_rate(50.0, 24.0, speed))
                    } else {
                        closure.min(INITIAL_SILENCE_MS)
                    };
                }
                out.push(Sound {
                    av: if def.voiced { 0.6 } else { 0.0 },
                    tilt: 24.0,
                    f0_shift: if def.voiced { -0.5 } else { 0.0 },
                    av_end: 0.6,
                    noise: true,
                    ..Sound::new(ph, Part::Closure, closure)
                });
                out.push(Sound {
                    av: if def.voiced { 0.45 } else { 0.0 },
                    tilt: if def.voiced { 8.0 } else { 0.0 },
                    burst: def.af,
                    noise: true,
                    ..Sound::new(ph, Part::Release, friction)
                });
            }

            PhClass::Fricative if ph == Ph::EsF => {
                // The friction of f builds up gradually, as the lip comes to
                // the teeth: from 20 to 3 dB under its top in 49 ms at the
                // head of a word (median of 14 words of three Latin American
                // men, Lingua Libre; section 7 of docs/spanish.md), against
                // the 2 ms of ch. The share and its level are provisional.
                let ramp = 0.4 * ms;
                out.push(Sound { af: F_ONSET_SHARE * def.af, noise: true, ..plain(ramp) });
                out.push(Sound { af: def.af, noise: true, ..plain(ms - ramp) });
            }

            PhClass::Fricative if ph == Ph::EsS => {
                let after_voice = previous.is_some_and(|previous| previous.ph.def().voiced);
                let rise: &[f32] = if after_voice { &S_RISE } else { &[] };
                let rise_ms = if after_voice { S_RISE_SHARE * ms } else { 0.0 };
                let fall_ms = S_FALL_SHARE * ms;
                let friction = |share: f32, ms: f32| Sound { af: share * def.af, noise: true, ..plain(ms) };
                out.extend(rise.iter().map(|&share| friction(share, rise_ms / rise.len() as f32)));
                out.push(friction(1.0, ms - rise_ms - fall_ms));
                out.extend(S_FALL.iter().map(|&share| friction(share, fall_ms / S_FALL.len() as f32)));
            }

            PhClass::Fricative => {
                out.push(Sound { af: def.af, ah: def.ah, noise: true, ..plain(ms) });
            }

            PhClass::Silence => {}
        }
    }

    /// The velars are closed where the vowel has the back of the tongue, front
    /// before i and e, back before o and u (the line is provisional).
    fn place(&self, ph: Ph, vowel: Option<[f32; 3]>) -> Option<[f32; 2]> {
        let velar = matches!(ph, Ph::EsK | Ph::EsG | Ph::EsGh | Ph::EsX | Ph::EsNg);
        velar.then(|| {
            let f2 = vowel.map_or(1500.0, |vowel| vowel[1]);
            let place = (620.0 + 0.78 * f2).clamp(1100.0, 2300.0);
            [place, if f2 > 1500.0 { place + 450.0 } else { 2250.0 }]
        })
    }

    /// The sound a velar takes its place from: the vowel or glide it is
    /// released into (the [w] of cuadro, juego, agua), through an r or l of
    /// its onset (grupo, clase); the vowel before it where it closes a
    /// syllable (the g of signo, magnesio, segmento: across the nasal, the
    /// vowel after it had made [ɣ̞] after o and a a palatal glide, and after i
    /// a back one). A velar nasal shares the place of the velar after it.
    /// Coarticulation of a velar with the vowels next to it, not with one
    /// beyond another consonant: Avelino (the allophones and where they stand);
    /// that the context of a coda is the vowel before it is our reading
    /// (provisional).
    fn context(&self, utt: &Utterance, i: usize) -> Option<usize> {
        let phones = &utt.phones;
        let velar = |k: usize| phones.get(k).is_some_and(|p| matches!(p.ph, Ph::EsK | Ph::EsG | Ph::EsGh | Ph::EsX));
        let nasal = phones.get(i).is_some_and(|p| p.ph == Ph::EsNg);
        if nasal && velar(i + 1) {
            return self.context(utt, i + 1);
        }
        if !velar(i) && !nasal {
            return None;
        }
        let vocalic = |k: usize| phones.get(k).is_some_and(|p| p.ph.is_spanish_vowel());
        let liquid = |k: usize| phones.get(k).is_some_and(|p| matches!(p.ph, Ph::EsTap | Ph::EsTrill | Ph::EsL));
        if vocalic(i + 1) {
            Some(i + 1)
        } else if liquid(i + 1) && vocalic(i + 2) {
            Some(i + 2)
        } else if i > 0 && vocalic(i - 1) {
            Some(i - 1)
        } else {
            None
        }
    }

    /// The lips open fastest (provisional).
    fn opening(&self, ph: Ph) -> (f32, f32) {
        match ph {
            Ph::EsP | Ph::EsB => (0.70, 9.0),
            Ph::EsT | Ph::EsD => (0.62, 12.0),
            _ => (0.50, 16.0),
        }
    }

    /// All provisional.
    fn levels(&self) -> Levels {
        Levels {
            decline: 0.10,
            final_gain: 0.85,
            final_tilt: 2.0,
            final_fade: 0.75,
            affricate_attack: 1.1,
            voiceless_pitch: 0.5,
        }
    }

    fn melody(&self, utt: &Utterance, syllables: &[Syllable], total_ms: f32, speed: f32) -> Vec<(f32, f32)> {
        prosody::melody(utt, syllables, total_ms, speed)
    }
}

/// r and rr: contacts of the tongue tip in a vocalic stretch. The tap has one,
/// the trill two or three at any rate: that, not the length alone, is what
/// tells pero from perro.
fn rhotic(phone: &Phone, previous: Option<&Phone>, next: Option<&Phone>, ms: f32, speed: f32, out: &mut Vec<Sound>) {
    let ph = phone.ph;
    let def = ph.def();
    let vocalic = |ms: f32, av: f32| Sound { av, tilt: 1.5, ..Sound::new(ph, Part::Plain, ms) };
    let contact = |ms: f32| Sound { av: def.av, tilt: 8.0, f0_shift: -0.3, ..Sound::new(ph, Part::Plain, ms) };
    // The tongue tip leaves the ridge with a faint click.
    let release = |ms: f32, av: f32| Sound { burst: def.af, burst_decay: 3.0, noise: true, ..vocalic(ms, av) };
    let beside_vowel = previous.is_some_and(|previous| previous.ph.is_spanish_vowel());
    if ph == Ph::EsTrill {
        let count = contacts(ms);
        let openings = count - 1;
        let wanted = count as f32 * TRILL_CONTACT_MS + openings as f32 * TRILL_OPENING_MS;
        let share = ms / wanted;
        let closed = (TRILL_CONTACT_MS * share).max(CONTACT_FLOOR_MS);
        let open = ((ms - count as f32 * closed) / openings as f32).max(OPENING_FLOOR_MS);
        if !beside_vowel {
            out.push(vocalic(at_rate(14.0, OPENING_FLOOR_MS, speed), 0.6));
        }
        for k in 0..count {
            out.push(contact(closed));
            if k < openings {
                out.push(release(open, 0.95));
            }
        }
        out.push(release(at_rate(8.0, 4.0, speed), 0.8));
        return;
    }
    let closed = at_rate(TAP_CONTACT_MS, 0.0, speed).max(TAP_CONTACT_FLOOR_MS);
    // After an approximant the tongue goes on into the contact: d and r are
    // one short dip in the native hidratar, hidráulico and adrenalina, with
    // no vowel between them. A vowel there had made the d of midrange a glide
    // of the i (heard as "mirange"; section 7 of docs/spanish.md).
    let approximant = previous.is_some_and(|previous| matches!(previous.ph, Ph::EsBh | Ph::EsDh | Ph::EsGh));
    if !beside_vowel && !approximant {
        let vowel = if is_voiceless(previous) { VOWEL_BEFORE_TAP_VOICELESS_MS } else { VOWEL_BEFORE_TAP_VOICED_MS };
        out.push(vocalic(at_rate(vowel, 12.0, speed), 0.75));
    }
    out.push(contact(closed));
    let rest = (ms - closed).max(4.0);
    match next {
        Some(next) if next.ph.is_spanish_vowel() => out.push(release(rest.min(at_rate(12.0, 4.0, speed)), 0.85)),
        // Before a consonant or a pause a short vocalic stretch lets the
        // contact be heard (provisional; the r of a coda varies most of all).
        Some(_) => out.push(release(rest.max(at_rate(16.0, 8.0, speed)), 0.6)),
        None => out.push(Sound { av_end: 0.3, ..release(rest.max(at_rate(26.0, 12.0, speed)), 0.5) }),
    }
}
