//! The vowels of each accent: where their formants lie and how long they
//! are. The consonants' places are in `phones.rs`; they are the same in the
//! three accents as far as the sources read say.
//!
//! Every number is a published one, read in the paper itself and listed in
//! `tools/english/measurements/vowels.tsv`; `docs/english.md`, "Vowels",
//! names the papers and what was checked. All are adult men.
//!
//! - **General American**: Hillenbrand, Getty, Clark and Wheeler 1995 (H95,
//!   Table V; 45 men, mostly Michigan) for the vowels that do not move, and
//!   the same study's data file for where *hayed* and *hoed* begin and end
//!   (H95d, at 20 % and 80 %); Lee, Potamianos and Narayanan 2014 (L14,
//!   Tables II and IV, men of 25 to 50) for PRICE, MOUTH and CHOICE.
//! - **Standard Southern British**: Williams 2013 (W13, Tables 4.3 and 4.4):
//!   7 men of 18 to 30 from the Home Counties. Deterding 1997's BBC
//!   broadcasters of the 1980s are an older voice and are not used.
//! - **General Australian**: Elvin, Williams and Escudero 2016 (E16, Table
//!   I): 7 men of 18 to 30 from Western Sydney.
//!
//! Durations: General American has Klatt 1979's inherent and shortest
//! durations (K79, Table 1). The British and Australian studies measured
//! durations in frames of their own, so they give the *proportions* of the
//! vowels to one another, and the scale is K79's: W13's durations times
//! 1.85 and E16's times 1.29, the mean ratio of K79's KIT, DRESS, STRUT and
//! FOOT to theirs (the four vowels that are short in every accent). A
//! shortest duration is K79's of the nearest American vowel.

use super::accent::Accent;
use crate::formant::phones::Ph;

/// A vowel of an accent.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Vowel {
    /// F1 to F3 where the vowel begins.
    pub start: [f32; 3],
    /// ... and where it ends, if it moves.
    pub end: Option<[f32; 3]>,
    /// The inherent duration and the shortest one (ms), as K79 uses them.
    pub inherent: f32,
    pub shortest: f32,
    /// The vowel in the IPA, as the descriptions of the accent write it.
    pub ipa: &'static str,
}

const fn still(ipa: &'static str, f: [f32; 3], inherent: f32, shortest: f32) -> Vowel {
    Vowel { start: f, end: None, inherent, shortest, ipa }
}

const fn moving(ipa: &'static str, start: [f32; 3], end: [f32; 3], inherent: f32, shortest: f32) -> Vowel {
    Vowel { start, end: Some(end), inherent, shortest, ipa }
}

/// How the time of a diphthong is divided: the steady start and the steady
/// end of a vowel that lasts `ms`; the glide between them has the rest.
///
/// Gay 1968 (G68: Haskins SR-15/16 pp. 97-109, the preprint of JASA 44:1570;
/// Table I, p. 100: five men of the New York City area, CVC words in
/// sentences, at three rates of their own) has, slow, moderate and fast, the
/// whole diphthong, its steady start and its steady end in ms: ɔɪ 249, 90,
/// 29; 179, 57, 14; 112, 21, none. aɪ 217, 66, 28; 157, 39, 22; 105, 17,
/// none. aʊ 216, 33, 32; 153, 21, 20; 106, 6, 2. eɪ 203, 9, 22; 134, 4, 18;
/// 91, none, 7. oʊ 203, 13, 18; 147, 6, 11; 95, 2, none. "Only /ɔɪ, aɪ/
/// contain relatively prominent steady states, at onset. Offset steady
/// states are considerably shorter" (p. 99). Between two of his rates the
/// times follow the line through them, beyond the slow one that line goes
/// on, and under the fast one they shrink with the vowel.
///
/// The start keeps at least 15 % of the vowel, the time the formants need
/// out of the consonant before it (provisional). The British and Australian
/// vowels of the same five lexical sets have the same division: no source
/// read has theirs (provisional). The other vowels that move (NEAR, CURE and
/// the like) have none here and are made of two halves.
pub(super) fn steady_ends(ph: Ph, ms: f32) -> Option<(f32, f32)> {
    // [whole, steady start, steady end] at the slow, the moderate and the fast rate
    let rates: [[f32; 3]; 3] = match ph {
        Ph::EnChoice => [[249.0, 90.0, 29.0], [179.0, 57.0, 14.0], [112.0, 21.0, 0.0]],
        Ph::EnPrice => [[217.0, 66.0, 28.0], [157.0, 39.0, 22.0], [105.0, 17.0, 0.0]],
        Ph::EnMouth => [[216.0, 33.0, 32.0], [153.0, 21.0, 20.0], [106.0, 6.0, 2.0]],
        Ph::EnFace => [[203.0, 9.0, 22.0], [134.0, 4.0, 18.0], [91.0, 0.0, 7.0]],
        Ph::EnGoat => [[203.0, 13.0, 18.0], [147.0, 6.0, 11.0], [95.0, 2.0, 0.0]],
        _ => return None,
    };
    let [slow, moderate, fast] = rates;
    let at = |k: usize| {
        if ms < fast[0] {
            fast[k] * ms / fast[0]
        } else {
            let (a, b) = if ms < moderate[0] { (fast, moderate) } else { (moderate, slow) };
            a[k] + (b[k] - a[k]) * (ms - a[0]) / (b[0] - a[0])
        }
    };
    let min_start = if ph == Ph::EnPrice { 0.25 } else { 0.15 };
    let start = at(1).clamp(min_start * ms, 0.45 * ms);
    let end = at(2).clamp(0.16 * ms, 0.25 * ms);
    Some((start, end))
}

/// The dark l (feel, milk, bottle, Michael): higher F1 (~425 Hz) prevents
/// post-vocalic and syllabic dark /l/ from muffling into /w/ or /u/, while
/// low F2 (~910 Hz) keeps the velarized dark quality (EW92, K80).
pub(super) const DARK_L: [f32; 3] = [405.0, 960.0, 2820.0];

/// The r after a vowel in General American (car, hard): HA95 Table 7.3,
/// with crisp F3 lowering so post-vocalic rhoticity is unmistakable.
pub(super) const FINAL_R: [f32; 3] = [430.0, 1360.0, 1680.0];

// The schwa of running speech in each accent.
const SCHWA_US: [f32; 3] = [500.0, 1480.0, 2500.0];
const SCHWA_GB: [f32; 3] = [525.0, 1440.0, 2480.0];
const SCHWA_AU: [f32; 3] = [520.0, 1480.0, 2470.0];
pub(super) const FINAL_SCHWA_AU: [f32; 3] = [640.0, 1290.0, 2520.0];

/// The vowel a phone is in an accent.
pub(super) fn vowel(ph: Ph, accent: Accent) -> Vowel {
    match accent {
        Accent::Us => american(ph),
        Accent::Gb => british(ph),
        Accent::Au => australian(ph),
    }
}

/// General American: H95, L14, Peterson & Barney 1952 (TRAP without Michigan
/// Northern Cities raising) and K80 (diphthong endpoints); durations K79.
fn american(ph: Ph) -> Vowel {
    match ph {
        Ph::EnFleece => still("i", [310.0, 2290.0, 2980.0], 148.0, 50.0),
        Ph::EnKit => still("ɪ", [415.0, 1980.0, 2650.0], 122.0, 42.0),
        Ph::EnDress => still("ɛ", [555.0, 1800.0, 2560.0], 138.0, 56.0),
        // Standard GenAm /æ/ (Peterson & Barney 1952: 660, 1720, 2410; K80),
        // cleanly lower than DRESS (H95's Michigan speakers had Northern Cities
        // raising at F1=588, making "bath" sound like "beth").
        Ph::EnTrap => still("æ", [675.0, 1730.0, 2500.0], 178.0, 58.0),
        Ph::EnPalm => still("ɑ", [750.0, 1230.0, 2500.0], 188.0, 68.0),
        Ph::EnThought => still("ɔ", [610.0, 930.0, 2500.0], 188.0, 68.0),
        Ph::EnFoot => still("ʊ", [455.0, 1100.0, 2410.0], 138.0, 48.0),
        Ph::EnGoose => still("u", [355.0, 980.0, 2320.0], 172.0, 56.0),
        Ph::EnStrut => still("ʌ", [625.0, 1210.0, 2520.0], 130.0, 48.0),
        Ph::EnNurse => still("ɝ", [475.0, 1360.0, 1690.0], 162.0, 56.0),
        Ph::EnErr => still("ɚ", [475.0, 1360.0, 1690.0], 116.0, 44.0),
        // Full diphthong trajectories (L14, K80 Table II) so glides are crisp
        Ph::EnFace => moving("eɪ", [505.0, 1840.0, 2580.0], [345.0, 2230.0, 2790.0], 172.0, 65.0),
        Ph::EnGoat => moving("oʊ", [530.0, 1040.0, 2400.0], [385.0, 860.0, 2380.0], 180.0, 65.0),
        Ph::EnPrice => moving("aɪ", [735.0, 1260.0, 2540.0], [390.0, 2140.0, 2750.0], 195.0, 76.0),
        Ph::EnMouth => moving("aʊ", [760.0, 1400.0, 2520.0], [430.0, 940.0, 2420.0], 200.0, 78.0),
        Ph::EnChoice => moving("ɔɪ", [545.0, 980.0, 2550.0], [365.0, 2060.0, 2720.0], 205.0, 82.0),
        Ph::EnHappy => still("i", [330.0, 2260.0, 2940.0], 112.0, 42.0),
        Ph::EnSchwa => still("ə", SCHWA_US, 108.0, 42.0),
        // General American has no LOT, NEAR, SQUARE or CURE of its own: the
        // mapping gives PALM, and KIT, DRESS and FOOT with r
        _ => {
            let row = ph.def();
            still("", row.f, row.dur, row.min_dur)
        }
    }
}

/// Standard Southern British (RP / contemporary SSB): W13, Deterding 1997
/// (TRAP, STRUT, PALM), Hawkins & Midgley 2005, and full closing diphthong
/// endpoints (W13's 25%/75% /fVf/ points stopped short of the true target).
/// Durations preserve the British short/long contrast at conversational tempo.
fn british(ph: Ph) -> Vowel {
    match ph {
        Ph::EnFleece => still("iː", [295.0, 2280.0, 2960.0], 170.0, 50.0),
        Ph::EnKit => still("ɪ", [415.0, 1900.0, 2580.0], 118.0, 42.0),
        Ph::EnDress => still("ɛ", [565.0, 1680.0, 2500.0], 134.0, 52.0),
        // Contemporary SSB open front [a] (Deterding 1997: 690, 1550;
        // Hawkins & Midgley 2005): clearly open and distinct from American [æ],
        // yet front enough not to merge into STRUT/PALM.
        Ph::EnTrap => still("a", [710.0, 1520.0, 2460.0], 148.0, 52.0),
        Ph::EnPalm => still("ɑː", [660.0, 1060.0, 2420.0], 196.0, 68.0),
        Ph::EnStrut => still("ʌ", [640.0, 1220.0, 2400.0], 130.0, 48.0),
        Ph::EnNurse => still("ɜː", [535.0, 1420.0, 2480.0], 190.0, 58.0),
        Ph::EnLot => still("ɒ", [560.0, 940.0, 2400.0], 130.0, 50.0),
        Ph::EnFoot => still("ʊ", [425.0, 1140.0, 2350.0], 122.0, 46.0),
        Ph::EnThought => still("ɔː", [435.0, 760.0, 2450.0], 192.0, 68.0),
        Ph::EnGoose => still("uː", [315.0, 1460.0, 2240.0], 172.0, 54.0),
        // Full British diphthong trajectories: central-to-rounded-back GOAT [əʊ],
        // crisp closing PRICE [aɪ] and MOUTH [aʊ].
        Ph::EnFace => moving("eɪ", [545.0, 1760.0, 2500.0], [355.0, 2180.0, 2740.0], 184.0, 65.0),
        Ph::EnGoat => moving("əʊ", [530.0, 1340.0, 2400.0], [385.0, 1020.0, 2320.0], 182.0, 65.0),
        Ph::EnPrice => moving("aɪ", [685.0, 1180.0, 2420.0], [390.0, 2060.0, 2680.0], 194.0, 76.0),
        Ph::EnMouth => moving("aʊ", [720.0, 1320.0, 2420.0], [425.0, 950.0, 2340.0], 198.0, 78.0),
        Ph::EnChoice => moving("ɔɪ", [475.0, 880.0, 2400.0], [370.0, 1980.0, 2600.0], 198.0, 82.0),
        Ph::EnSquare => still("ɛː", [575.0, 1680.0, 2500.0], 192.0, 72.0),
        Ph::EnNear => moving("ɪə", [390.0, 2020.0, 2620.0], [515.0, 1480.0, 2480.0], 188.0, 72.0),
        Ph::EnCure => moving("ʊə", [430.0, 1120.0, 2350.0], [525.0, 1420.0, 2460.0], 188.0, 72.0),
        Ph::EnHappy => still("i", [315.0, 2240.0, 2920.0], 108.0, 40.0),
        Ph::EnSchwa => still("ə", SCHWA_GB, 106.0, 40.0),
        _ => {
            let row = ph.def();
            still("", row.f, row.dur, row.min_dur)
        }
    }
}

/// General Australian: E16 and Cox 2006 / CP07, keeping every characteristic
/// Australian vowel shift (raised KIT/DRESS/SQUARE, fronted GOOSE, lowered
/// FACE, backed PRICE, fronted MOUTH, central-to-fronted GOAT) while giving
/// diphthongs full closing targets (E16's 76% points stopped mid-glide).
fn australian(ph: Ph) -> Vowel {
    match ph {
        // Subtle characteristic Australian FLEECE onglide
        Ph::EnFleece => moving("iː", [385.0, 2060.0, 2760.0], [310.0, 2300.0, 2920.0], 172.0, 50.0),
        Ph::EnKit => still("ɪ", [370.0, 2100.0, 2740.0], 118.0, 42.0),
        Ph::EnDress => still("e", [540.0, 1860.0, 2640.0], 134.0, 52.0),
        Ph::EnSquare => still("eː", [535.0, 1900.0, 2670.0], 190.0, 72.0),
        Ph::EnNurse => still("ɜː", [520.0, 1500.0, 2480.0], 188.0, 58.0),
        Ph::EnNear => moving("ɪə", [355.0, 2140.0, 2800.0], [490.0, 1580.0, 2560.0], 188.0, 72.0),
        Ph::EnTrap => still("æ", [745.0, 1620.0, 2510.0], 155.0, 52.0),
        Ph::EnStrut => still("ɐ", [690.0, 1260.0, 2530.0], 134.0, 48.0),
        Ph::EnPalm => still("ɐː", [710.0, 1240.0, 2580.0], 196.0, 68.0),
        Ph::EnLot => still("ɔ", [590.0, 990.0, 2520.0], 134.0, 50.0),
        Ph::EnThought => still("oː", [465.0, 800.0, 2580.0], 192.0, 68.0),
        Ph::EnFoot => still("ʊ", [415.0, 1020.0, 2450.0], 122.0, 46.0),
        Ph::EnGoose => still("ʉː", [335.0, 1740.0, 2240.0], 170.0, 54.0),
        Ph::EnChoice => moving("oɪ", [485.0, 950.0, 2500.0], [385.0, 2000.0, 2600.0], 194.0, 82.0),
        Ph::EnFace => moving("æɪ", [665.0, 1690.0, 2500.0], [395.0, 2180.0, 2800.0], 184.0, 65.0),
        Ph::EnGoat => moving("əʉ", [585.0, 1340.0, 2360.0], [405.0, 1520.0, 2240.0], 180.0, 65.0),
        Ph::EnMouth => moving("æɔ", [700.0, 1760.0, 2500.0], [455.0, 980.0, 2420.0], 198.0, 78.0),
        Ph::EnPrice => moving("ɑe", [680.0, 1090.0, 2520.0], [460.0, 1960.0, 2620.0], 194.0, 76.0),
        Ph::EnCure => moving("ʊə", [415.0, 1020.0, 2450.0], [505.0, 1420.0, 2480.0], 188.0, 72.0),
        Ph::EnHappy => still("i", [325.0, 2260.0, 2900.0], 108.0, 40.0),
        Ph::EnSchwa => still("ə", SCHWA_AU, 106.0, 40.0),
        _ => {
            let row = ph.def();
            still("", row.f, row.dur, row.min_dur)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::en::phones;

    /// Every vowel has a row of its own in every accent it occurs in, and the
    /// accents are not one another's copies.
    #[test]
    fn the_accents_have_vowels_of_their_own() {
        let vowels = phones::ALL.iter().copied().filter(|ph| ph.is_vowel());
        let mut differ = 0;
        for ph in vowels {
            let [us, gb, au] = Accent::ALL.map(|accent| vowel(ph, accent));
            for one in [us, gb, au] {
                assert!(one.start[0] > 200.0 && one.start[0] < one.start[1] && one.start[1] < one.start[2], "{ph:?}");
                assert!(one.shortest > 0.0 && one.shortest < one.inherent, "{ph:?}");
            }
            differ += usize::from(us.start != gb.start) + usize::from(gb.start != au.start);
        }
        assert!(differ >= 36, "{differ}");
        // TRAP is fronter in American than in contemporary British; GOOSE is
        // central/fronted in British and Australian and back in American
        let f2 = |ph, accent| vowel(ph, accent).start[1];
        assert!(f2(Ph::EnTrap, Accent::Us) > f2(Ph::EnTrap, Accent::Gb) + 150.0);
        assert!(f2(Ph::EnGoose, Accent::Us) < 1100.0 && f2(Ph::EnGoose, Accent::Au) > 1600.0);
        // FACE begins far lower in Australian English than in American
        assert!(vowel(Ph::EnFace, Accent::Au).start[0] > vowel(Ph::EnFace, Accent::Us).start[0] + 150.0);
    }
}
