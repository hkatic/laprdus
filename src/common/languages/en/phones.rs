//! The phones of English: their rows in the table of the synthesizer.
//!
//! Every phone is English alone (`Ph::En...`); no row of another language is
//! used, even where the IPA symbol is the same. A row holds what is the same
//! in the three accents: the class of the sound, the place of a consonant
//! (the frequencies its neighbours start from), its noise. The vowels differ
//! by accent, and `acoustics.rs` gives each accent its own frequencies and
//! lengths; the frequencies in a vowel's row here are the General American
//! ones and are used only where an accent has none of its own.
//!
//! The values are published ones, read in the papers themselves and listed in
//! `tools/english/measurements/`; `docs/english.md` names every source with
//! its table and page. What carries the word *provisional* has no source yet
//! and waits for a measurement.
//!
//! - **K80**: D. H. Klatt, "Software for a cascade/parallel formant
//!   synthesizer", JASA 67(3), 1980, Tables II and III (pp. 986-987): values
//!   for synthesis matched to the author's own General American.
//! - **K79**: D. H. Klatt, "Synthesis by rule of segmental durations in
//!   English sentences", Proc. 9th ICPhS II, 1979, Table 1 (p. 292).
//! - **H95**: Hillenbrand, Getty, Clark and Wheeler 1995, JASA 97(5),
//!   Table V: 45 men.
//! - **JWW00**: Jongman, Wayland and Wong 2000, JASA 108(3): the fricatives
//!   of 20 speakers; Table III the locus equations, Table IV the F2 of men.
//! - **EW92**: Espy-Wilson 1992, JASA 92(2), Table VI: the semivowels of two
//!   men and two women.
//! - **HA95**: Hagiwara 1995, UCLA Working Papers in Phonetics 90, Tables
//!   7.1 to 7.3: the r of six men.

use crate::formant::phones::{NoiseSpec, Ph, PhClass, PhDef};

/// Every English phone, in the order of `Ph`.
pub(crate) const ALL: [Ph; 48] = [
    Ph::EnKit,
    Ph::EnDress,
    Ph::EnTrap,
    Ph::EnLot,
    Ph::EnStrut,
    Ph::EnFoot,
    Ph::EnFleece,
    Ph::EnGoose,
    Ph::EnPalm,
    Ph::EnThought,
    Ph::EnNurse,
    Ph::EnFace,
    Ph::EnGoat,
    Ph::EnPrice,
    Ph::EnChoice,
    Ph::EnMouth,
    Ph::EnNear,
    Ph::EnSquare,
    Ph::EnCure,
    Ph::EnSchwa,
    Ph::EnHappy,
    Ph::EnErr,
    Ph::EnP,
    Ph::EnB,
    Ph::EnT,
    Ph::EnD,
    Ph::EnK,
    Ph::EnG,
    Ph::EnCh,
    Ph::EnJh,
    Ph::EnF,
    Ph::EnV,
    Ph::EnTh,
    Ph::EnDh,
    Ph::EnS,
    Ph::EnZ,
    Ph::EnSh,
    Ph::EnZh,
    Ph::EnH,
    Ph::EnM,
    Ph::EnN,
    Ph::EnNg,
    Ph::EnL,
    Ph::EnR,
    Ph::EnJ,
    Ph::EnW,
    Ph::EnFlap,
    Ph::EnGlottal,
];

/// The name of a phone in the traces of the tests and of
/// `examples/english_phones.rs`: the lexical set of a vowel, the IPA letter
/// of a consonant. A vowel has no one IPA symbol here, because the accents
/// say it differently; `acoustics::ipa()` has the symbol of each.
pub(crate) fn name(ph: Ph) -> &'static str {
    match ph {
        Ph::EnKit => "KIT",
        Ph::EnDress => "DRESS",
        Ph::EnTrap => "TRAP",
        Ph::EnLot => "LOT",
        Ph::EnStrut => "STRUT",
        Ph::EnFoot => "FOOT",
        Ph::EnFleece => "FLEECE",
        Ph::EnGoose => "GOOSE",
        Ph::EnPalm => "PALM",
        Ph::EnThought => "THOUGHT",
        Ph::EnNurse => "NURSE",
        Ph::EnFace => "FACE",
        Ph::EnGoat => "GOAT",
        Ph::EnPrice => "PRICE",
        Ph::EnChoice => "CHOICE",
        Ph::EnMouth => "MOUTH",
        Ph::EnNear => "NEAR",
        Ph::EnSquare => "SQUARE",
        Ph::EnCure => "CURE",
        Ph::EnSchwa => "ə",
        Ph::EnHappy => "i",
        Ph::EnErr => "ɚ",
        Ph::EnP => "p",
        Ph::EnB => "b",
        Ph::EnT => "t",
        Ph::EnD => "d",
        Ph::EnK => "k",
        Ph::EnG => "ɡ",
        Ph::EnCh => "tʃ",
        Ph::EnJh => "dʒ",
        Ph::EnF => "f",
        Ph::EnV => "v",
        Ph::EnTh => "θ",
        Ph::EnDh => "ð",
        Ph::EnS => "s",
        Ph::EnZ => "z",
        Ph::EnSh => "ʃ",
        Ph::EnZh => "ʒ",
        Ph::EnH => "h",
        Ph::EnM => "m",
        Ph::EnN => "n",
        Ph::EnNg => "ŋ",
        Ph::EnL => "l",
        Ph::EnR => "ɹ",
        Ph::EnJ => "j",
        Ph::EnW => "w",
        Ph::EnFlap => "ɾ",
        Ph::EnGlottal => "ʔ",
        _ => "",
    }
}

const NO_NOISE: NoiseSpec =
    NoiseSpec { fa: [0.0; 3], f: [3000.0, 4500.0, 6500.0], b: [800.0, 1000.0, 1500.0], a: [0.0; 3], bypass: 0.0 };

const SILENT: PhDef = PhDef {
    cls: PhClass::Silence,
    voiced: false,
    f: [500.0, 1500.0, 2500.0],
    loc: [500.0, 1500.0, 2500.0],
    coart: [1.0; 3],
    bw: [80.0, 100.0, 160.0],
    f4: 3500.0,
    av: 0.0,
    ah: 0.0,
    af: 0.0,
    tilt: 0.0,
    dur: 60.0,
    min_dur: 20.0,
    tr_out: 40.0,
    rank: 0,
    tgt_coart: 0.0,
    noise: NO_NOISE,
};

// The order of the sounds where two meet: the one with the higher rank sets
// the frequencies at the boundary by its place, and the other moves from
// there to its own. Vowels and h (which has the vowel's shape) give way to
// everything; the approximants to the nasals and obstruents.
const RANK_VOWEL: i32 = 1;
const RANK_APPROXIMANT: i32 = 3;
const RANK_TAP: i32 = 5;
const RANK_NASAL: i32 = 6;
const RANK_FRICATIVE: i32 = 7;
const RANK_STOP: i32 = 8;

/// A vowel: F1 to F4 and their bandwidths B1 to B3, the inherent and the
/// shortest duration (K79, the American ones; `acoustics.rs` has each
/// accent's).
const fn vowel(f: [f32; 4], bw: [f32; 3], dur: f32, min_dur: f32) -> PhDef {
    let f3 = [f[0], f[1], f[2]];
    PhDef {
        cls: PhClass::Vowel,
        voiced: true,
        f: f3,
        loc: f3,
        coart: [0.5; 3],
        bw,
        f4: f[3],
        av: 1.0,
        dur,
        min_dur,
        // provisional: how long a neighbour of the same kind takes to arrive
        tr_out: 40.0,
        rank: RANK_VOWEL,
        ..SILENT
    }
}

/// An approximant: its own F1 to F3 with their bandwidths, how far the vowel
/// beside it colours it, and the time a vowel takes to leave it.
const fn approximant(cls: PhClass, f: [f32; 3], bw: [f32; 3], colour: f32, tr_out: f32, dur: f32, min: f32) -> PhDef {
    PhDef {
        cls,
        voiced: true,
        f,
        loc: f,
        // provisional: the boundary lies a third of the way to the vowel
        coart: [0.3; 3],
        bw,
        // K80 p. 987: the voicing of a sonorant before a vowel is about 10 dB
        // under the vowel's; the realization sets the level by position
        av: 0.6,
        dur,
        min_dur: min,
        tr_out,
        rank: RANK_APPROXIMANT,
        tgt_coart: colour,
        ..SILENT
    }
}

/// A nasal: the murmur's F1 to F4 (an F4 of 0 is the voice's own) and the
/// bandwidths of the first three, and the F2 and F3 its neighbours start
/// from with the share of the vowel in them.
const fn nasal(murmur: [f32; 4], bw: [f32; 3], locus: [f32; 2], slope: [f32; 2], dur: f32, min: f32) -> PhDef {
    PhDef {
        cls: PhClass::Nasal,
        voiced: true,
        f: [murmur[0], murmur[1], murmur[2]],
        f4: if murmur[3] > 0.0 { murmur[3] } else { SILENT.f4 },
        loc: [murmur[0], locus[0], locus[1]],
        coart: [0.0, slope[0], slope[1]],
        bw,
        av: 0.55,
        dur,
        min_dur: min,
        // provisional
        tr_out: 35.0,
        rank: RANK_NASAL,
        ..SILENT
    }
}

/// An obstruent: its class and voicing, the F1 to F3 its neighbours start
/// from (`locus`) with the share of the vowel in each (`slope`: the slope of
/// the locus equation), the bandwidths while it lasts, the time a vowel
/// takes to leave it, and its noise.
#[allow(clippy::too_many_arguments)]
const fn obstruent(
    cls: PhClass,
    voiced: bool,
    locus: [f32; 3],
    slope: [f32; 3],
    bw: [f32; 3],
    tr_out: f32,
    dur: f32,
    min: f32,
    noise: NoiseSpec,
) -> PhDef {
    PhDef {
        cls,
        voiced,
        f: locus,
        loc: locus,
        coart: slope,
        bw,
        dur,
        min_dur: min,
        tr_out,
        rank: match cls {
            PhClass::Fricative => RANK_FRICATIVE,
            PhClass::Tap => RANK_TAP,
            _ => RANK_STOP,
        },
        noise,
        ..SILENT
    }
}

/// Noise with fixed peaks: frequencies, bandwidths (provisional) and shares.
const fn peaks(f: [f32; 3], b: [f32; 3], a: [f32; 3]) -> NoiseSpec {
    NoiseSpec { fa: [0.0; 3], f, b, a, bypass: 0.0 }
}

/// Noise that follows the formants F2 to F4 (`fa`), with fixed peaks above.
const fn shaped(fa: [f32; 3], f: [f32; 3], b: [f32; 3], a: [f32; 3]) -> NoiseSpec {
    NoiseSpec { fa, f, b, a, bypass: 0.0 }
}

/// Noise without a shape of its own (the lips make no cavity in front of
/// them), with one faint peak.
const fn flat(peak: f32, share: f32) -> NoiseSpec {
    NoiseSpec { fa: [0.0; 3], f: [3000.0, 4500.0, peak], b: [800.0, 1000.0, 2000.0], a: [0.0, 0.0, share], bypass: 1.0 }
}

// The F2 a vowel starts from after a consonant is a line of the vowel's own
// F2 (the locus equation). JWW00 Table III gives slope and intercept for the
// four places of the fricatives, men and women together: labiodental 0.768
// and 356 Hz, dental 0.530 and 879, alveolar 0.517 and 914, palato-alveolar
// 0.505 and 1065. The frequency where the line meets F2 = F2 is
// intercept / (1 - slope): 1534, 1870, 1892, 2152 Hz; the men's F2 at the
// onset of the vowel is 0.908, 0.928, 0.926, 0.933 of everybody's (Table
// IV), which gives the men's loci below.
const LABIAL_F2: f32 = 1393.0;
const LABIAL_SLOPE: f32 = 0.768;
const DENTAL_F2: f32 = 1735.0;
const DENTAL_SLOPE: f32 = 0.530;
const ALVEOLAR_F2: f32 = 1752.0;
const ALVEOLAR_SLOPE: f32 = 0.517;
const PALATAL_F2: f32 = 2008.0;
const PALATAL_SLOPE: f32 = 0.505;
// The stops and n have lines of their own. SS96 Table 1 (p. 940), twenty-two
// men, the vowel after the consonant in "Say CVt again": t 0.23 and 1495 Hz,
// d at its burst 0.26 and 1418 Hz (the two where the formants set out, which
// is where the builder starts them; at the first pulse of the voice d has
// 0.40 and 1117 Hz, the line of the tap, which has no burst), n at the end
// of its murmur 0.48 and 899 Hz. The loci are intercept / (1 - slope).
const T_F2: f32 = 1942.0;
const T_SLOPE: f32 = 0.23;
const D_F2: f32 = 1916.0;
const D_SLOPE: f32 = 0.26;
const TAP_F2: f32 = 1862.0;
const TAP_SLOPE: f32 = 0.40;
const N_F2: f32 = 1729.0;
const N_SLOPE: f32 = 0.48;
// b: F94 Table 2 (p. 604), ten speakers, five of them men: 0.80 and 244.3
// Hz, and the men's part of that as for the fricatives made with the lips
// (0.908): 222 Hz. p and m have the line of b: no source read has theirs
// (provisional).
const BILABIAL_F2: f32 = 1109.0;
const BILABIAL_SLOPE: f32 = 0.80;
// F3 and its share of the vowel: K80's F3, the share provisional.
const F3_SLOPE: f32 = 0.5;
// F1 is low while the mouth is closed or narrowed, whatever the vowel: K80's
// F1 of each consonant, a fifth of the way to the vowel (provisional).
const F1_SLOPE: f32 = 0.2;
// The velars before front vowels (K80); `velar_onset()` moves them with the
// vowel.
const VELAR_F2: f32 = 1990.0;
const VELAR_F3: f32 = 2850.0;

/// The F2 a vowel sets out from after k and g, and ends at before them and
/// before ŋ, by its own F2. F94's appendix (p. 610; ten speakers, five of
/// them men) has F2 at the onset and in the middle of the vowel after g:
/// 1916 and 1608 Hz (ʌ), 1885 and 1468 (ɑ), 1573 and 1289 (ɔ), 1966 and 1708
/// (uw); 2596 and 2630 (iy), 2385 and 2168 (ɪ), 2436 and 2421 (ey), 2308 and
/// 1912 (æ): the line "is considerably flatter in the context of front as
/// compared with back vowels" (p. 602). The two lines fitted to these are
/// 0.905 F2 + 462 and 0.375 F2 + 1575; the men's intercepts are 0.924 of
/// everybody's (the mean of JWW00's four places, Table IV: no velar is
/// among them), 426 and 1455 Hz, and the lines meet at 1942 Hz. After k no
/// source was read, and none for the end of a vowel before a velar: the
/// same lines (provisional).
pub(super) fn velar_onset(vowel_f2: f32) -> f32 {
    if vowel_f2 < 1942.0 { 0.905 * vowel_f2 + 426.0 } else { 0.375 * vowel_f2 + 1455.0 }
}

/// The burst of k and g before a vowel that is not front: "the second
/// formant is a front cavity resonance for velars before nonfront vowels
/// and A2 should be set to about 60 dB" (K80 p. 987), 7 dB over the third
/// formant's 53 of the row, which is "appropriate only ... before front
/// vowels". Z76 found the burst of k at 2720 Hz before front vowels, 1770
/// before back unrounded and 1250 before back rounded ones (p. 119; three
/// men), where the second formant sets out (`velar_onset()`: 1250 Hz before
/// a vowel of 910).
pub(super) const VELAR_BACK_BURST: NoiseSpec =
    shaped([1.0, 0.45, 0.14], [3750.0, 4900.0, 6500.0], [700.0, 1000.0, 1600.0], [0.18, 0.18, 0.0]);

/// The antiresonance of a nasal's murmur and the pole that comes with it:
/// the frequency and bandwidth of each (Hz). The antiresonance lies at 750
/// to 1250 Hz in m and at 1450 to 2700 in n (FU62 in R82 Table 1): "typical
/// of the /n/ configuration, the antiresonance occurs at 1700 cps", and in
/// m "in the vicinity of the second pole" (FU61 p. 186); its bandwidth "is
/// much wider for /n/ (typically 500 cps) than for /m/ (mostly 100 cps, or
/// less)" (p. 188). The pole is the one of FU62's that the row does not
/// have: 1360 Hz in m, 1450 in n; its bandwidth is the third pole's
/// (provisional). The antiresonance of ŋ lies above 3000 Hz, over the poles
/// that tell it, and is left out.
pub(super) const fn murmur_zero(ph: Ph) -> Option<[f32; 4]> {
    match ph {
        Ph::EnM => Some([1000.0, 100.0, 1360.0, 250.0]),
        Ph::EnN => Some([1700.0, 500.0, 1450.0, 250.0]),
        _ => None,
    }
}

/// The row of an English phone.
pub(crate) const fn phone(ph: Ph) -> PhDef {
    use PhClass::{Affricate, Fricative, Glide, Liquid, Stop, Tap};
    match ph {
        // ---- vowels: F1 to F4 of H95, bandwidths of K80 Table II, durations of K79 ----
        Ph::EnFleece => vowel([342.0, 2322.0, 3000.0, 3657.0], [45.0, 200.0, 400.0], 160.0, 50.0),
        Ph::EnKit => vowel([427.0, 2034.0, 2684.0, 3618.0], [50.0, 100.0, 140.0], 130.0, 40.0),
        Ph::EnFace => vowel([476.0, 2089.0, 2691.0, 3649.0], [70.0, 100.0, 200.0], 190.0, 70.0),
        Ph::EnDress => vowel([580.0, 1799.0, 2605.0, 3677.0], [60.0, 90.0, 200.0], 150.0, 60.0),
        Ph::EnTrap => vowel([588.0, 1952.0, 2601.0, 3624.0], [70.0, 150.0, 320.0], 230.0, 60.0),
        Ph::EnPalm => vowel([768.0, 1333.0, 2522.0, 3687.0], [130.0, 70.0, 160.0], 240.0, 80.0),
        Ph::EnThought => vowel([652.0, 997.0, 2538.0, 3486.0], [90.0, 100.0, 80.0], 240.0, 80.0),
        Ph::EnGoat => vowel([497.0, 910.0, 2459.0, 3384.0], [80.0, 70.0, 70.0], 220.0, 70.0),
        Ph::EnFoot => vowel([469.0, 1122.0, 2434.0, 3400.0], [80.0, 100.0, 80.0], 160.0, 50.0),
        Ph::EnGoose => vowel([378.0, 997.0, 2343.0, 3357.0], [65.0, 110.0, 140.0], 210.0, 60.0),
        Ph::EnStrut => vowel([623.0, 1200.0, 2550.0, 3557.0], [80.0, 50.0, 140.0], 140.0, 50.0),
        Ph::EnNurse => vowel([474.0, 1379.0, 1710.0, 3334.0], [100.0, 60.0, 110.0], 180.0, 60.0),
        // The unstressed r-coloured vowel of General American: NURSE's
        // frequencies, the length of K79's schwa
        Ph::EnErr => vowel([474.0, 1379.0, 1710.0, 3334.0], [100.0, 60.0, 110.0], 120.0, 40.0),
        // The diphthongs: where they begin (L14, K80); `acoustics.rs` has
        // both ends for each accent. Bandwidths of K80 Table II.
        Ph::EnPrice => vowel([728.0, 1271.0, 2564.0, 3600.0], [100.0, 70.0, 200.0], 250.0, 90.0),
        Ph::EnMouth => vowel([781.0, 1447.0, 2551.0, 3600.0], [80.0, 70.0, 140.0], 260.0, 100.0),
        Ph::EnChoice => vowel([536.0, 1006.0, 2768.0, 3500.0], [80.0, 50.0, 130.0], 280.0, 110.0),
        // The vowels General American does not have as phones of their own:
        // the rows are the British and Australian ones of `acoustics.rs`
        // (W13, E16), with K80's bandwidths of the nearest American vowel and
        // K79's durations of beer, bear, poor
        Ph::EnLot => vowel([531.0, 958.0, 2260.0, 3486.0], [90.0, 100.0, 80.0], 150.0, 60.0),
        Ph::EnNear => vowel([348.0, 2165.0, 2845.0, 3618.0], [50.0, 100.0, 140.0], 230.0, 100.0),
        Ph::EnSquare => vowel([553.0, 1915.0, 2684.0, 3677.0], [60.0, 90.0, 200.0], 270.0, 100.0),
        Ph::EnCure => vowel([413.0, 991.0, 2478.0, 3400.0], [80.0, 100.0, 80.0], 230.0, 100.0),
        // The weak vowels. The schwa's frequencies are those of a neutral
        // tube of a man's length until an accent's are measured (provisional:
        // no source read gives the schwa of running speech); K79's duration.
        Ph::EnSchwa => vowel([500.0, 1500.0, 2500.0, 3500.0], [80.0, 100.0, 160.0], 120.0, 40.0),
        // happY: FLEECE's quality (the phonology sources: tense in all three
        // accents), the length of a weak vowel
        Ph::EnHappy => vowel([342.0, 2322.0, 3000.0, 3657.0], [45.0, 200.0, 400.0], 120.0, 40.0),

        // ---- approximants ----
        // K80 Table III: w 290 610 2150, bandwidths 50 80 60
        Ph::EnW => approximant(Glide, [290.0, 610.0, 2150.0], [50.0, 80.0, 60.0], 0.1, 45.0, 80.0, 60.0),
        // K80: y 260 2070 3020, bandwidths 40 250 500
        Ph::EnJ => approximant(Glide, [260.0, 2070.0, 3020.0], [40.0, 250.0, 500.0], 0.1, 45.0, 80.0, 40.0),
        // HA95 Table 7.1, the r of six men at the start of a word: 297 1020
        // 1516; K80's bandwidths. No source read has the r of British or
        // Australian men, which the descriptions call the same sound.
        Ph::EnR => approximant(Liquid, [297.0, 1020.0, 1516.0], [70.0, 100.0, 120.0], 0.15, 45.0, 80.0, 30.0),
        // K80: l 310 1050 2880, bandwidths 50 100 280: the clear l before a
        // vowel. The dark one is `acoustics::DARK_L`.
        Ph::EnL => approximant(Liquid, [310.0, 1050.0, 2880.0], [50.0, 100.0, 280.0], 0.25, 40.0, 80.0, 40.0),

        // ---- nasals ----
        // The murmur. The lowest resonance is K80's: F1 480 with the nasal
        // pole at 270 and its zero at 450 (FU62 has the lowest pole at 280
        // to 300). Above it the poles of FU62, three men, as R82 Table 1
        // reprints them: m 950-980, 1360, 1950; n 1000, 1450, 2000; ŋ
        // 950-1150, 1700-2200, 2300-3000 (the middles here). The closed
        // mouth of m and n is a side branch: it puts an antiresonance and
        // one more pole among these (`murmur_zero()`, which has the pole the
        // row leaves out), and "the location of the antiresonance ... can be
        // regarded as the most important factor that separates the nasals"
        // (FU61 p. 188). No pole of m or n is given above 2000 Hz: their
        // fourth formant stays the voice's. Bandwidths: the third pole "200
        // cps to 300 cps, or more" (FU61 p. 188); the second K80's. The loci:
        // n its own (SS96), m that of b, ŋ that of the velars.
        Ph::EnM => nasal(
            [480.0, 965.0, 1950.0, 0.0],
            [40.0, 200.0, 250.0],
            [BILABIAL_F2, 2150.0],
            [BILABIAL_SLOPE, F3_SLOPE],
            70.0,
            60.0,
        ),
        Ph::EnN => {
            nasal([480.0, 1000.0, 2000.0, 0.0], [40.0, 300.0, 250.0], [N_F2, 2600.0], [N_SLOPE, F3_SLOPE], 65.0, 35.0)
        }
        Ph::EnNg => {
            nasal([480.0, 1050.0, 1950.0, 2650.0], [40.0, 300.0, 250.0], [VELAR_F2, VELAR_F3], [0.0, 0.0], 80.0, 50.0)
        }

        // ---- fricatives: F1, F3 and bandwidths of K80 Table III; F2 and its slope of JWW00 ----
        // f and v: K80 lets all of the noise bypass the resonators (AB 57);
        // JWW00's peak lies at 7.7 kHz in a spectrum that is nearly flat.
        Ph::EnF => obstruent(
            Fricative,
            false,
            [340.0, LABIAL_F2, 2080.0],
            [F1_SLOPE, LABIAL_SLOPE, F3_SLOPE],
            [200.0, 120.0, 150.0],
            40.0,
            120.0,
            60.0,
            flat(7700.0, 0.3),
        ),
        Ph::EnV => obstruent(
            Fricative,
            true,
            [220.0, LABIAL_F2, 2080.0],
            [F1_SLOPE, LABIAL_SLOPE, F3_SLOPE],
            [60.0, 90.0, 120.0],
            40.0,
            60.0,
            40.0,
            flat(7700.0, 0.3),
        ),
        // θ and ð: K80 AB 48 with a peak 20 dB under it (A6 28); JWW00's peak
        // at 7.5 kHz
        Ph::EnTh => obstruent(
            Fricative,
            false,
            [320.0, DENTAL_F2, 2540.0],
            [F1_SLOPE, DENTAL_SLOPE, F3_SLOPE],
            [200.0, 90.0, 200.0],
            40.0,
            110.0,
            40.0,
            flat(7500.0, 0.3),
        ),
        Ph::EnDh => obstruent(
            Fricative,
            true,
            [270.0, DENTAL_F2, 2540.0],
            [F1_SLOPE, DENTAL_SLOPE, F3_SLOPE],
            [60.0, 80.0, 170.0],
            40.0,
            50.0,
            30.0,
            flat(7500.0, 0.3),
        ),
        // s and z: K80 has one peak, the highest its 5 kHz band holds (A6).
        // JWW00 measured the peak at 6.8 kHz for men and women together and
        // the men's peaks 5 % under everybody's: 6.5 kHz, with a mean of
        // 6.1 kHz, so the lower shoulder is the stronger one.
        Ph::EnS => obstruent(
            Fricative,
            false,
            [320.0, ALVEOLAR_F2, 2530.0],
            [F1_SLOPE, ALVEOLAR_SLOPE, F3_SLOPE],
            [200.0, 80.0, 200.0],
            40.0,
            125.0,
            50.0,
            peaks([4900.0, 6500.0, 8200.0], [1200.0, 1400.0, 1800.0], [0.35, 1.0, 0.3]),
        ),
        Ph::EnZ => obstruent(
            Fricative,
            true,
            [240.0, ALVEOLAR_F2, 2530.0],
            [F1_SLOPE, ALVEOLAR_SLOPE, F3_SLOPE],
            [70.0, 60.0, 180.0],
            40.0,
            75.0,
            40.0,
            peaks([4900.0, 6500.0, 8200.0], [1200.0, 1400.0, 1800.0], [0.35, 1.0, 0.3]),
        ),
        // ʃ and ʒ: JWW00's peak at 3.8 kHz, the men's 5 % lower, 3.6 kHz, and
        // a mean of 4.2 kHz; K80 has the strongest share at F3 (A3 57) and
        // the ones above it 9 to 11 dB under.
        Ph::EnSh => obstruent(
            Fricative,
            false,
            [300.0, PALATAL_F2, 2750.0],
            [F1_SLOPE, PALATAL_SLOPE, F3_SLOPE],
            [200.0, 100.0, 300.0],
            45.0,
            125.0,
            50.0,
            peaks([2750.0, 3650.0, 5200.0], [500.0, 800.0, 1500.0], [0.45, 1.0, 0.4]),
        ),
        // K80 has no ʒ: the place and noise of ʃ, the F1 and bandwidths of
        // the voiced affricate
        Ph::EnZh => obstruent(
            Fricative,
            true,
            [260.0, PALATAL_F2, 2750.0],
            [F1_SLOPE, PALATAL_SLOPE, F3_SLOPE],
            [60.0, 80.0, 270.0],
            45.0,
            70.0,
            40.0,
            peaks([2750.0, 3650.0, 5200.0], [500.0, 800.0, 1500.0], [0.45, 1.0, 0.4]),
        ),
        // h has the shape of the vowel after it (K80 p. 987), with a wide
        // first formant; the realization gives it breath and no voice
        Ph::EnH => PhDef { cls: Fricative, bw: [300.0, 100.0, 160.0], dur: 80.0, min_dur: 20.0, ..SILENT },

        // ---- affricates: K80 Table III, the fricative part: A3 44, A4 60, A5 53, A6 53 ----
        Ph::EnCh => obstruent(
            Affricate,
            false,
            [350.0, PALATAL_F2, 2820.0],
            [F1_SLOPE, PALATAL_SLOPE, F3_SLOPE],
            [200.0, 90.0, 300.0],
            45.0,
            130.0,
            90.0,
            peaks([2800.0, 3650.0, 5200.0], [500.0, 800.0, 1500.0], [0.16, 1.0, 0.45]),
        ),
        Ph::EnJh => obstruent(
            Affricate,
            true,
            [260.0, PALATAL_F2, 2820.0],
            [F1_SLOPE, PALATAL_SLOPE, F3_SLOPE],
            [60.0, 80.0, 270.0],
            45.0,
            100.0,
            70.0,
            peaks([2800.0, 3650.0, 5200.0], [500.0, 800.0, 1500.0], [0.16, 1.0, 0.45]),
        ),

        // ---- stops: F1, F3 and bandwidths of K80 Table III, the bursts after its amplitudes ----
        // p and b: all of the burst bypasses the resonators (AB 63)
        Ph::EnP => obstruent(
            Stop,
            false,
            [400.0, BILABIAL_F2, 2150.0],
            [F1_SLOPE, BILABIAL_SLOPE, F3_SLOPE],
            [300.0, 150.0, 220.0],
            35.0,
            85.0,
            50.0,
            flat(7000.0, 0.0),
        ),
        Ph::EnB => obstruent(
            Stop,
            true,
            [200.0, BILABIAL_F2, 2150.0],
            [F1_SLOPE, BILABIAL_SLOPE, F3_SLOPE],
            [60.0, 110.0, 130.0],
            35.0,
            80.0,
            50.0,
            flat(7000.0, 0.0),
        ),
        // t: the burst is "rather broad-band" and lies "primarily ... above
        // 2,000 Hz" (Z76 p. 111); its strongest frequency is 3,900 Hz before
        // a vowel that is neither rounded nor r-coloured (p. 112; three men,
        // in a band that ended at 5 kHz, as K80's: A3 30, A4 45, A5 57, A6
        // 63). The shares above the peak are provisional.
        Ph::EnT => obstruent(
            Stop,
            false,
            [400.0, T_F2, 2600.0],
            [F1_SLOPE, T_SLOPE, F3_SLOPE],
            [300.0, 120.0, 250.0],
            40.0,
            65.0,
            40.0,
            shaped([0.0, 0.02, 0.13], [3900.0, 4900.0, 6500.0], [700.0, 1000.0, 1600.0], [1.0, 0.7, 0.5]),
        ),
        // d: A3 47, A4 60, A5 62, A6 60; the strongest frequency 3,530 Hz
        // before a vowel that is neither rounded nor r-coloured (Z76 p. 115)
        Ph::EnD => obstruent(
            Stop,
            true,
            [200.0, D_F2, 2600.0],
            [F1_SLOPE, D_SLOPE, F3_SLOPE],
            [60.0, 100.0, 170.0],
            40.0,
            65.0,
            40.0,
            shaped([0.0, 0.18, 0.8], [3530.0, 4900.0, 6500.0], [700.0, 1000.0, 1600.0], [1.0, 0.8, 0.4]),
        ),
        // k and g before front vowels: A2 0, A3 53, A4 43, A5 45, A6 45.
        // Before the others the burst is `VELAR_BACK_BURST`.
        Ph::EnK => obstruent(
            Stop,
            false,
            [300.0, VELAR_F2, VELAR_F3],
            [F1_SLOPE, 0.0, 0.0],
            [250.0, 160.0, 330.0],
            50.0,
            65.0,
            50.0,
            shaped([0.0, 1.0, 0.32], [3750.0, 4900.0, 6500.0], [700.0, 1000.0, 1600.0], [0.4, 0.4, 0.0]),
        ),
        Ph::EnG => obstruent(
            Stop,
            true,
            [200.0, VELAR_F2, VELAR_F3],
            [F1_SLOPE, 0.0, 0.0],
            [60.0, 150.0, 280.0],
            50.0,
            65.0,
            50.0,
            shaped([0.0, 1.0, 0.32], [3750.0, 4900.0, 6500.0], [700.0, 1000.0, 1600.0], [0.4, 0.4, 0.0]),
        ),
        // The tap of "water" and "ladder" in General American and Australian
        // English: the place of d, a contact of 20 to 40 ms (K79; HJS10)
        Ph::EnFlap => obstruent(
            Tap,
            true,
            [300.0, TAP_F2, 2600.0],
            [0.5, TAP_SLOPE, F3_SLOPE],
            [60.0, 100.0, 170.0],
            20.0,
            20.0,
            20.0,
            NO_NOISE,
        ),
        // The glottal stop has no place of its own: the vowels beside it keep
        // their shape (K79's Q, 20 ms)
        Ph::EnGlottal => PhDef { cls: Stop, dur: 20.0, min_dur: 20.0, ..SILENT },
        _ => SILENT,
    }
}
