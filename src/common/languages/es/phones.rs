//! The phones of Latin American Spanish: their IPA symbols and acoustic
//! targets.
//!
//! Every phone is Spanish alone (`Ph::Es...`); the rows of the other
//! languages are not used, even where the IPA symbol is the same. Formants
//! and durations are published measurements of Latin American men where there
//! are any, each named at its value; what carries the word *provisional* is a
//! working value that waits for a measurement or a listener. `docs/spanish.md`
//! has the whole table with the sources.
//!
//! - **Chládková 2011**: K. Chládková, P. Escudero, P. Boersma,
//!   "Context-specific acoustic differences between Peruvian and Iberian
//!   Spanish vowels", JASA 130(1), Table I, p. 420: geometric means of ten men
//!   from Lima (F1 and F2 alone).
//! - **Godínez 1978**: M. Godínez, "A comparative study of some Romance
//!   vowels", UCLA Working Papers in Phonetics 41, Table 2, p. 9: six men from
//!   Tijuana, isolated vowels (here F3 alone).
//! - **Avelino**: H. Avelino, "Mexico City Spanish", Journal of the IPA,
//!   doi:10.1017/S0025100316000232: the allophones and where they stand.
//! - **Pineda**: L. Pineda et al., "The Corpus DIMEx100: transcription and
//!   evaluation", Table 12, pp. 366-367: mean durations of Mexican Spanish.
//! - **Colombia**: our own measurement of OpenSLR 72 (es_co_male, CC BY-SA
//!   4.0), 13 of its 17 men, read sentences aligned with this engine's own
//!   rendering; Praat's Burg LPC under 5000 Hz. Figures alone; nothing of the
//!   recordings is here. `docs/spanish.md` has the method and its limits.

use crate::formant::phones::{NoiseSpec, Ph, PhClass, PhDef};

/// Every Spanish phone, in the order of `Ph`.
pub(crate) const ALL: [Ph; 32] = [
    Ph::EsA,
    Ph::EsE,
    Ph::EsI,
    Ph::EsO,
    Ph::EsU,
    Ph::EsJ,
    Ph::EsW,
    Ph::EsP,
    Ph::EsT,
    Ph::EsK,
    Ph::EsB,
    Ph::EsD,
    Ph::EsG,
    Ph::EsBh,
    Ph::EsDh,
    Ph::EsGh,
    Ph::EsYe,
    Ph::EsYeStop,
    Ph::EsCh,
    Ph::EsF,
    Ph::EsS,
    Ph::EsX,
    Ph::EsM,
    Ph::EsMf,
    Ph::EsNt,
    Ph::EsN,
    Ph::EsNj,
    Ph::EsNg,
    Ph::EsNy,
    Ph::EsL,
    Ph::EsTap,
    Ph::EsTrill,
];

/// The IPA symbol of a Spanish phone, for tests and the inspection example.
pub(crate) fn ipa(ph: Ph) -> &'static str {
    match ph {
        Ph::EsA => "a",
        Ph::EsE => "e",
        Ph::EsI => "i",
        Ph::EsO => "o",
        Ph::EsU => "u",
        Ph::EsJ => "j",
        Ph::EsW => "w",
        Ph::EsP => "p",
        Ph::EsT => "t̪",
        Ph::EsK => "k",
        Ph::EsB => "b",
        Ph::EsD => "d̪",
        Ph::EsG => "ɡ",
        Ph::EsBh => "β̞",
        Ph::EsDh => "ð̞",
        Ph::EsGh => "ɣ̞",
        Ph::EsYe => "ʝ",
        Ph::EsYeStop => "ɟʝ",
        Ph::EsCh => "tʃ",
        Ph::EsF => "f",
        Ph::EsS => "s",
        Ph::EsX => "x",
        Ph::EsM => "m",
        Ph::EsMf => "ɱ",
        Ph::EsNt => "n̪",
        Ph::EsN => "n",
        Ph::EsNj => "nʲ",
        Ph::EsNg => "ŋ",
        Ph::EsNy => "ɲ",
        Ph::EsL => "l",
        Ph::EsTap => "ɾ",
        Ph::EsTrill => "r",
        _ => "",
    }
}

const SILENT: PhDef = PhDef {
    cls: PhClass::Silence,
    voiced: false,
    f: [500.0, 1500.0, 2500.0],
    loc: [500.0, 1500.0, 2500.0],
    coart: [1.0; 3],
    bw: [80.0, 110.0, 160.0],
    f4: 3500.0,
    av: 0.0,
    ah: 0.0,
    af: 0.0,
    tilt: 0.0,
    dur: 60.0,
    min_dur: 22.0,
    tr_out: 40.0,
    rank: 0,
    tgt_coart: 0.0,
    noise: NoiseSpec { fa: [0.0; 3], f: [2500.0, 4000.0, 6000.0], b: [600.0, 900.0, 1400.0], a: [0.0; 3], bypass: 0.0 },
};

/// Formants, bandwidths, level, duration of the unstressed vowel.
const fn vowel(f: [f32; 4], bw: [f32; 3], av: f32, dur: f32) -> PhDef {
    let f3 = [f[0], f[1], f[2]];
    PhDef {
        cls: PhClass::Vowel,
        voiced: true,
        f: f3,
        loc: f3,
        coart: [0.5; 3],
        bw,
        f4: f[3],
        av,
        dur,
        min_dur: 26.0,
        tr_out: 40.0,
        rank: 1,
        ..SILENT
    }
}

/// A voiced continuant with formants of its own: target, level, duration, how
/// far it takes the colour of the vowels around it, transition, dominance.
const fn continuant(cls: PhClass, f: [f32; 3], av: f32, dur: f32, colour: f32, tr_out: f32, rank: i32) -> PhDef {
    PhDef {
        cls,
        voiced: true,
        f,
        loc: f,
        coart: [0.3; 3],
        bw: [80.0, 120.0, 180.0],
        av,
        dur,
        tr_out,
        rank,
        tgt_coart: colour,
        ..SILENT
    }
}

/// Murmur F2 and F3, the oral place the vowels are drawn to and how far it
/// gives way to them, duration.
const fn nasal(murmur: [f32; 2], place: [f32; 2], give: f32, dur: f32) -> PhDef {
    PhDef {
        cls: PhClass::Nasal,
        voiced: true,
        f: [300.0, murmur[0], murmur[1]],
        loc: [300.0, place[0], place[1]],
        coart: [0.6, give, give],
        bw: [60.0, 260.0, 300.0],
        av: 0.95,
        dur,
        tr_out: 42.0,
        rank: 6,
        ..SILENT
    }
}

/// Loci F2 and F3 and how far they give way to the vowel, duration,
/// transition.
const fn obstruent(cls: PhClass, voiced: bool, place: [f32; 2], give: f32, dur: f32, tr_out: f32) -> PhDef {
    let f = [if voiced { 220.0 } else { 250.0 }, place[0], place[1]];
    PhDef {
        cls,
        voiced,
        f,
        loc: f,
        coart: [0.3, give, give],
        bw: [if voiced { 90.0 } else { 140.0 }, 140.0, 210.0],
        dur,
        tr_out,
        rank: if matches!(cls, PhClass::Fricative) { 7 } else { 8 },
        ..SILENT
    }
}

/// Friction level, its shares at F2-F4, the fixed peaks (frequency,
/// bandwidth, amplitude; in rising order) and the flat share.
const fn noisy(mut def: PhDef, af: f32, fa: [f32; 3], peaks: [[f32; 3]; 3], bypass: f32) -> PhDef {
    def.af = af;
    def.noise = NoiseSpec {
        fa,
        f: [peaks[0][0], peaks[1][0], peaks[2][0]],
        b: [peaks[0][1], peaks[1][1], peaks[2][1]],
        a: [peaks[0][2], peaks[1][2], peaks[2][2]],
        bypass,
    };
    def
}

/// The acoustic definition of a Spanish phone.
pub(crate) const fn phone(ph: Ph) -> PhDef {
    use PhClass::{Affricate, Fricative, Glide, Liquid, Stop, Tap};
    // A labial release is a weak click with most of its energy low
    // (provisional).
    const LABIAL: [[f32; 3]; 3] = [[400.0, 600.0, 0.7], [3800.0, 3000.0, 0.0], [6000.0, 3000.0, 0.0]];
    // A laminal dental release: diffuse, its energy highest at 5-8 kHz, and
    // under it at 1.5-3 kHz, 3-5 kHz 8 dB lower, as in the first 6 ms of the
    // bursts of 15 native words that begin with t (Lingua Libre, three men;
    // section 7 of docs/spanish.md). Ours had its top at 3.5-3.7 kHz, the
    // band the ear is sharpest in. The peaks' frequencies and widths are
    // provisional; d shares them, unmeasured.
    const DENTAL: [[f32; 3]; 3] = [[2600.0, 1400.0, 0.4], [5400.0, 2000.0, 0.45], [7000.0, 2000.0, 1.0]];
    const VELAR: [[f32; 3]; 3] = [[1900.0, 400.0, 0.0], [3500.0, 1100.0, 0.0], [5500.0, 2000.0, 0.06]];
    match ph {
        // ---- Vowels: F1, F2 Chládková 2011 (Lima); F3 Godínez 1978 (i, e, a)
        // and Colombia for o and u, whose F3 Godínez found scattered over
        // 1500-2500 Hz; F4 and the bandwidths provisional; durations Pineda,
        // the unstressed vowel.
        Ph::EsA => vowel([612.0, 1356.0, 2438.0, 3600.0], [100.0, 110.0, 150.0], 1.0, 76.0),
        Ph::EsE => vowel([455.0, 1929.0, 2731.0, 3600.0], [85.0, 115.0, 160.0], 0.92, 62.0),
        Ph::EsI => vowel([323.0, 2186.0, 2940.0, 3500.0], [75.0, 120.0, 190.0], 0.82, 59.0),
        Ph::EsO => vowel([483.0, 942.0, 2420.0, 3450.0], [90.0, 105.0, 160.0], 0.92, 68.0),
        Ph::EsU => vowel([371.0, 824.0, 2340.0, 3300.0], [80.0, 105.0, 160.0], 0.82, 56.0),

        // ---- Glides of the diphthongs: the high vowels moved a little
        // towards the edge of the space (provisional); durations Pineda.
        Ph::EsJ => continuant(Glide, [310.0, 2180.0, 2900.0], 0.82, 53.0, 0.20, 46.0, 2),
        Ph::EsW => continuant(Glide, [340.0, 760.0, 2350.0], 0.82, 49.0, 0.15, 46.0, 2),

        // ---- Stops. Loci provisional; durations Pineda (closure + release).
        Ph::EsP => noisy(obstruent(Stop, false, [800.0, 2150.0], 0.65, 86.0, 38.0), 0.40, [0.0; 3], LABIAL, 0.16),
        Ph::EsB => noisy(obstruent(Stop, true, [800.0, 2150.0], 0.65, 56.0, 38.0), 0.36, [0.0; 3], LABIAL, 0.14),
        Ph::EsT => {
            noisy(obstruent(Stop, false, [1600.0, 2650.0], 0.42, 77.0, 42.0), 0.26, [0.25, 0.3, 0.1], DENTAL, 0.04)
        }
        Ph::EsD => {
            noisy(obstruent(Stop, true, [1600.0, 2650.0], 0.42, 53.0, 42.0), 0.24, [0.25, 0.3, 0.1], DENTAL, 0.04)
        }
        // Before a and o the burst is lower (`segments()` in realization.rs).
        Ph::EsK => {
            noisy(obstruent(Stop, false, [1700.0, 2200.0], 0.45, 81.0, 55.0), 0.75, [1.0, 0.25, 0.1], VELAR, 0.01)
        }
        Ph::EsG => {
            noisy(obstruent(Stop, true, [1700.0, 2200.0], 0.45, 59.0, 55.0), 0.65, [1.0, 0.25, 0.1], VELAR, 0.01)
        }

        // ---- Approximants [β̞ ð̞ ɣ̞]: a dip of level and F1 without closure,
        // burst or friction (Avelino). Durations Pineda; levels provisional.
        // The velar takes its place from the vowels around it.
        Ph::EsBh => continuant(Glide, [340.0, 850.0, 2150.0], 0.50, 53.0, 0.30, 36.0, 3),
        Ph::EsDh => continuant(Glide, [350.0, 1550.0, 2600.0], 0.50, 47.0, 0.40, 38.0, 3),
        Ph::EsGh => continuant(Glide, [340.0, 1500.0, 2250.0], 0.50, 56.0, 0.80, 42.0, 3),

        // ---- y and ll: one palatal (yeísmo). Between vowels a narrow
        // continuant with a trace of friction, after a pause, n or l an
        // affricate (Avelino; RAE/ASALE, DPD, "yeísmo"). Durations
        // Pineda's Z and dZ; the level between vowels Colombia (12 dB under
        // the vowel), spectra provisional.
        Ph::EsYe => noisy(
            continuant(Glide, [280.0, 2150.0, 2950.0], 0.32, 77.0, 0.08, 50.0, 4),
            0.08,
            [0.2, 0.6, 1.0],
            [[3000.0, 900.0, 0.6], [4200.0, 1400.0, 0.4], [6000.0, 2000.0, 0.0]],
            0.02,
        ),
        Ph::EsYeStop => noisy(
            obstruent(Affricate, true, [2150.0, 2900.0], 0.12, 87.0, 50.0),
            0.12,
            [0.2, 0.6, 1.0],
            [[3000.0, 900.0, 0.8], [4200.0, 1400.0, 0.6], [6000.0, 2000.0, 0.0]],
            0.02,
        ),
        // ch: closure and friction Pineda (50 + 65 ms); level and centre of
        // the friction Colombia (4.5 kHz), its peaks provisional.
        Ph::EsCh => noisy(
            obstruent(Affricate, false, [1900.0, 2650.0], 0.28, 115.0, 48.0),
            0.36,
            [0.0; 3],
            [[2900.0, 700.0, 0.7], [3900.0, 1200.0, 1.0], [5700.0, 2100.0, 0.75]],
            0.0,
        ),

        // ---- Fricatives. Durations Pineda; spectra and levels provisional.
        // f: no friction through the formants, whose transfer function has no
        // prominent resonant peaks (Klatt 1980, II F); the peaks under the 8 kHz
        // cutoff of the friction and the level, 24 dB under the vowel, after
        // native words (Lingua Libre; docs/spanish.md, section 7). The peaks'
        // frequencies and widths are provisional.
        Ph::EsF => noisy(
            obstruent(Fricative, false, [1050.0, 2250.0], 0.70, 88.0, 36.0),
            0.065,
            [0.0; 3],
            [[1900.0, 2200.0, 0.5], [7100.0, 1800.0, 1.0], [7950.0, 1200.0, 0.3]],
            0.06,
        ),
        // s: laminal, the s of most of Latin America (seseo; RAE/ASALE, DPD,
        // "seseo"). Level and centre of the friction Colombia (-8 dB, 5.7 kHz).
        Ph::EsS => noisy(
            obstruent(Fricative, false, [1600.0, 2600.0], 0.45, 95.0, 42.0),
            0.36,
            [0.0; 3],
            [[4500.0, 1200.0, 0.55], [5600.0, 1600.0, 1.0], [7000.0, 2000.0, 0.50]],
            0.0,
        ),
        // j, g before e and i: velar friction through the vowel's own F2-F4
        // (Avelino: [x], not [h] or [χ], in Mexico City). The Colombian men
        // have a much weaker sound there, only 5 dB under the vowel: a regional
        // difference, not averaged in.
        Ph::EsX => noisy(
            PhDef {
                ah: 0.14,
                bw: [160.0, 160.0, 240.0],
                ..obstruent(Fricative, false, [1500.0, 2350.0], 0.85, 93.0, 36.0)
            },
            0.075,
            [1.0, 0.6, 0.4],
            [[1700.0, 500.0, 0.0], [3400.0, 1300.0, 0.2], [4800.0, 1800.0, 0.2]],
            0.01,
        ),

        // ---- Nasals: the place of the consonant that follows (Avelino).
        // Durations Pineda; murmurs and loci provisional, the murmurs' tilt
        // Colombia.
        Ph::EsM => nasal([1000.0, 2250.0], [850.0, 2150.0], 0.60, 74.0),
        Ph::EsMf => nasal([1050.0, 2250.0], [1000.0, 2200.0], 0.60, 66.0),
        Ph::EsNt => nasal([1500.0, 2550.0], [1600.0, 2650.0], 0.42, 66.0),
        Ph::EsN => nasal([1500.0, 2550.0], [1700.0, 2700.0], 0.42, 66.0),
        Ph::EsNj => nasal([1650.0, 2600.0], [2000.0, 2750.0], 0.25, 66.0),
        Ph::EsNg => nasal([1100.0, 2300.0], [1700.0, 2200.0], 0.45, 63.0),
        Ph::EsNy => nasal([1750.0, 2650.0], [2250.0, 2850.0], 0.10, 87.0),

        // ---- Liquids. A clear l (provisional; level Colombia). The r sounds:
        // the values of the vocalic stretch around the contacts; `av` is the
        // level left during a contact: the one touch of a tap is light (8 dB
        // under the vowel in the Colombian recordings), those of a trill deep
        // (18 dB).
        Ph::EsL => {
            PhDef { bw: [70.0, 110.0, 110.0], ..continuant(Liquid, [330.0, 1550.0, 2600.0], 0.66, 64.0, 0.30, 42.0, 4) }
        }
        Ph::EsTap | Ph::EsTrill => noisy(
            PhDef {
                av: if matches!(ph, Ph::EsTap) { 0.24 } else { 0.10 },
                min_dur: 18.0,
                ..continuant(
                    Tap,
                    [440.0, 1450.0, 2350.0],
                    0.0,
                    if matches!(ph, Ph::EsTap) { 45.0 } else { 77.0 },
                    0.0,
                    40.0,
                    5,
                )
            },
            0.12,
            [0.5, 1.0, 0.6],
            [[3400.0, 1300.0, 0.3], [5000.0, 2000.0, 0.0], [7000.0, 2000.0, 0.0]],
            0.02,
        ),
        _ => SILENT,
    }
}
