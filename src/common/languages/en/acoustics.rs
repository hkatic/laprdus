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
    Some((at(1).clamp(0.15 * ms, 0.5 * ms), at(2).clamp(0.0, 0.25 * ms)))
}

/// The dark l (feel, milk): K80's l before a vowel (310, 1050, 2880 Hz)
/// moved by the ratio of Espy-Wilson's l after a vowel to her l before one
/// (EW92 Table VI: F1 465 to 399, F2 898 to 1074, F3 2630 to 2553).
pub(super) const DARK_L: [f32; 3] = [361.0, 878.0, 2967.0];

/// The r after a vowel in General American (car, hard): HA95 Table 7.3, six
/// men.
pub(super) const FINAL_R: [f32; 3] = [437.0, 1392.0, 1768.0];

// The schwa. No source read measures the schwa of running speech for any of
// the accents (provisional, all three). General American: a neutral tube of
// a man's length. British: the quality of NURSE, with which Lindsey 2012
// groups it (W13's NURSE). Australian: the quality of NURSE (E16), and that
// of STRUT at the end of a word, where the Macquarie description hears "the
// vowel in cut" (`FINAL_SCHWA_AU`).
const SCHWA_US: [f32; 3] = [500.0, 1500.0, 2500.0];
const SCHWA_GB: [f32; 3] = [564.0, 1386.0, 2484.0];
const SCHWA_AU: [f32; 3] = [537.0, 1475.0, 2467.0];
pub(super) const FINAL_SCHWA_AU: [f32; 3] = [688.0, 1226.0, 2552.0];

/// The vowel a phone is in an accent.
pub(super) fn vowel(ph: Ph, accent: Accent) -> Vowel {
    match accent {
        Accent::Us => american(ph),
        Accent::Gb => british(ph),
        Accent::Au => australian(ph),
    }
}

/// General American: H95, H95d and L14; durations K79.
fn american(ph: Ph) -> Vowel {
    match ph {
        Ph::EnFleece => still("i", [342.0, 2322.0, 3000.0], 160.0, 50.0),
        Ph::EnKit => still("ɪ", [427.0, 2034.0, 2684.0], 130.0, 40.0),
        Ph::EnDress => still("ɛ", [580.0, 1799.0, 2605.0], 150.0, 60.0),
        Ph::EnTrap => still("æ", [588.0, 1952.0, 2601.0], 230.0, 60.0),
        Ph::EnPalm => still("ɑ", [768.0, 1333.0, 2522.0], 240.0, 80.0),
        Ph::EnThought => still("ɔ", [652.0, 997.0, 2538.0], 240.0, 80.0),
        Ph::EnFoot => still("ʊ", [469.0, 1122.0, 2434.0], 160.0, 50.0),
        Ph::EnGoose => still("u", [378.0, 997.0, 2343.0], 210.0, 60.0),
        Ph::EnStrut => still("ʌ", [623.0, 1200.0, 2550.0], 140.0, 50.0),
        Ph::EnNurse => still("ɝ", [474.0, 1379.0, 1710.0], 180.0, 60.0),
        Ph::EnErr => still("ɚ", [474.0, 1379.0, 1710.0], 120.0, 40.0),
        Ph::EnFace => moving("eɪ", [479.0, 2089.0, 2699.0], [400.0, 2229.0, 2742.0], 190.0, 70.0),
        Ph::EnGoat => moving("oʊ", [511.0, 936.0, 2455.0], [435.0, 898.0, 2448.0], 220.0, 70.0),
        Ph::EnPrice => moving("aɪ", [728.0, 1271.0, 2564.0], [411.0, 2136.0, 2753.0], 250.0, 90.0),
        Ph::EnMouth => moving("aʊ", [781.0, 1447.0, 2551.0], [567.0, 1142.0, 2659.0], 260.0, 100.0),
        Ph::EnChoice => moving("ɔɪ", [536.0, 1006.0, 2768.0], [367.0, 2002.0, 2765.0], 280.0, 110.0),
        Ph::EnHappy => still("i", [342.0, 2322.0, 3000.0], 120.0, 40.0),
        Ph::EnSchwa => still("ə", SCHWA_US, 120.0, 40.0),
        // General American has no LOT, NEAR, SQUARE or CURE of its own: the
        // mapping gives PALM, and KIT, DRESS and FOOT with r
        _ => {
            let row = ph.def();
            still("", row.f, row.dur, row.min_dur)
        }
    }
}

/// Standard Southern British: W13; durations W13 times 1.85.
fn british(ph: Ph) -> Vowel {
    match ph {
        Ph::EnFleece => still("iː", [300.0, 2279.0, 2967.0], 205.0, 50.0),
        Ph::EnKit => still("ɪ", [426.0, 1891.0, 2562.0], 133.0, 40.0),
        Ph::EnDress => still("ɛ", [585.0, 1633.0, 2474.0], 154.0, 60.0),
        Ph::EnTrap => still("a", [745.0, 1332.0, 2436.0], 183.0, 60.0),
        Ph::EnPalm => still("ɑː", [605.0, 1030.0, 2313.0], 298.0, 80.0),
        Ph::EnStrut => still("ʌ", [614.0, 1158.0, 2195.0], 152.0, 50.0),
        Ph::EnNurse => still("ɜː", [564.0, 1386.0, 2484.0], 285.0, 60.0),
        Ph::EnLot => still("ɒ", [531.0, 958.0, 2260.0], 154.0, 60.0),
        Ph::EnFoot => still("ʊ", [448.0, 1182.0, 2190.0], 139.0, 50.0),
        Ph::EnThought => still("ɔː", [414.0, 755.0, 2289.0], 259.0, 80.0),
        Ph::EnGoose => still("uː", [312.0, 1571.0, 2189.0], 204.0, 60.0),
        Ph::EnFace => moving("eɪ", [569.0, 1697.0, 2490.0], [363.0, 2115.0, 2710.0], 246.0, 70.0),
        Ph::EnGoat => moving("əʊ", [543.0, 1322.0, 2219.0], [370.0, 1453.0, 2217.0], 233.0, 70.0),
        Ph::EnPrice => moving("aɪ", [618.0, 1052.0, 2281.0], [529.0, 1561.0, 2454.0], 252.0, 90.0),
        Ph::EnMouth => moving("aʊ", [707.0, 1329.0, 2296.0], [569.0, 1078.0, 2211.0], 276.0, 100.0),
        Ph::EnChoice => moving("ɔɪ", [438.0, 903.0, 2314.0], [374.0, 1787.0, 2361.0], 250.0, 110.0),
        // W13 has no NEAR, SQUARE or CURE (provisional, all three). SQUARE
        // is a long DRESS today (Lindsey 2012; Wells 2001): DRESS's quality,
        // PALM's length. NEAR begins at KIT and CURE at FOOT, and both end
        // half way to NURSE; the length of the diphthongs.
        Ph::EnSquare => still("ɛː", [585.0, 1633.0, 2474.0], 298.0, 100.0),
        Ph::EnNear => moving("ɪə", [426.0, 1891.0, 2562.0], [495.0, 1639.0, 2523.0], 250.0, 100.0),
        Ph::EnCure => moving("ʊə", [448.0, 1182.0, 2190.0], [506.0, 1284.0, 2337.0], 250.0, 100.0),
        Ph::EnHappy => still("i", [300.0, 2279.0, 2967.0], 120.0, 40.0),
        Ph::EnSchwa => still("ə", SCHWA_GB, 120.0, 40.0),
        _ => {
            let row = ph.def();
            still("", row.f, row.dur, row.min_dur)
        }
    }
}

/// General Australian: E16; durations E16 times 1.29.
fn australian(ph: Ph) -> Vowel {
    match ph {
        // FLEECE begins lower and further back than it ends (the onglide of
        // the descriptions): E16's two points
        Ph::EnFleece => moving("iː", [407.0, 2051.0, 2774.0], [323.0, 2280.0, 2907.0], 217.0, 50.0),
        Ph::EnKit => still("ɪ", [378.0, 2079.0, 2732.0], 130.0, 40.0),
        Ph::EnDress => still("e", [575.0, 1820.0, 2642.0], 151.0, 60.0),
        Ph::EnSquare => still("eː", [553.0, 1915.0, 2684.0], 263.0, 100.0),
        Ph::EnNurse => still("ɜː", [537.0, 1475.0, 2467.0], 252.0, 60.0),
        Ph::EnNear => moving("ɪə", [348.0, 2165.0, 2845.0], [405.0, 2069.0, 2714.0], 264.0, 100.0),
        Ph::EnTrap => still("æ", [776.0, 1609.0, 2519.0], 194.0, 60.0),
        Ph::EnStrut => still("ɐ", [688.0, 1226.0, 2552.0], 161.0, 50.0),
        Ph::EnPalm => still("ɐː", [711.0, 1173.0, 2627.0], 280.0, 80.0),
        Ph::EnLot => still("ɔ", [601.0, 994.0, 2564.0], 166.0, 60.0),
        Ph::EnThought => still("oː", [484.0, 798.0, 2635.0], 258.0, 80.0),
        Ph::EnFoot => still("ʊ", [413.0, 991.0, 2478.0], 139.0, 50.0),
        Ph::EnGoose => still("ʉː", [342.0, 1736.0, 2214.0], 191.0, 60.0),
        Ph::EnChoice => moving("oɪ", [487.0, 960.0, 2517.0], [412.0, 1870.0, 2457.0], 227.0, 110.0),
        Ph::EnFace => moving("æɪ", [661.0, 1701.0, 2506.0], [432.0, 2154.0, 2803.0], 230.0, 70.0),
        Ph::EnGoat => moving("əʉ", [588.0, 1359.0, 2326.0], [454.0, 1577.0, 2220.0], 213.0, 70.0),
        Ph::EnMouth => moving("æɔ", [644.0, 1734.0, 2519.0], [692.0, 1212.0, 2532.0], 262.0, 100.0),
        // E16's duration of this vowel is a misprint; MOUTH's is used
        // (provisional)
        Ph::EnPrice => moving("ɑe", [663.0, 1095.0, 2552.0], [676.0, 1578.0, 2468.0], 262.0, 90.0),
        // CURE is two vowels or THOUGHT in Australian English (the mapping);
        // the row stands for a word that keeps it (provisional)
        Ph::EnCure => moving("ʊə", [413.0, 991.0, 2478.0], [475.0, 1233.0, 2473.0], 264.0, 100.0),
        Ph::EnHappy => still("i", [323.0, 2280.0, 2907.0], 120.0, 40.0),
        Ph::EnSchwa => still("ə", SCHWA_AU, 120.0, 40.0),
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
        // TRAP is a front vowel in American and Australian English and an
        // open central one in British; GOOSE is central in British and
        // Australian English and back in American
        let f2 = |ph, accent| vowel(ph, accent).start[1];
        assert!(f2(Ph::EnTrap, Accent::Us) > 1900.0 && f2(Ph::EnTrap, Accent::Gb) < 1400.0);
        assert!(f2(Ph::EnGoose, Accent::Us) < 1100.0 && f2(Ph::EnGoose, Accent::Au) > 1600.0);
        // FACE begins far lower in Australian English than in American
        assert!(vowel(Ph::EnFace, Accent::Au).start[0] > vowel(Ph::EnFace, Accent::Us).start[0] + 150.0);
    }
}
