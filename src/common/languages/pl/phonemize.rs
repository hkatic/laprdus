//! Polish letters to phones for one word, the voicing of a clause, and the
//! place of the stress.
//!
//! The pronunciation is the careful standard one (wymowa staranna) of B.
//! Dunaj, "Zasady poprawnej wymowy polskiej", Język Polski 86/3 (2006), pp.
//! 161-172, written up after the Commission for Language Culture of the
//! Polish Academy of Sciences discussed it; its sections are cited as
//! "Dunaj §". Where Dunaj accepts two variants as equally correct, the
//! comment says which one is coded and why; the other goes to the tester.
//! The stress is on the second syllable from the end (Dunaj § 19; the lesson
//! "Zasady akcentowania wyrazów w języku polskim" of the Zintegrowana
//! Platforma Edukacyjna); its exceptions follow with the stress rules.
//!
//! A word may hold "-" between two letters that are two sounds, where the
//! letters would otherwise make one (mar-znąć, pod-ziemny, s-inus,
//! ne-utralny), as WSJP writes them (Zasady opracowania WSJP PAN, 2.5).

use super::apart::apart;
use crate::formant::phones::{Ph, Phone};
use crate::text::frontend::Word;
use crate::text::frontend::letters::MARK_STRESS;

/// A phone written w (or v): a [v] that is devoiced after and before
/// voiceless consonants but voices nothing before it (Dunaj § 18.1).
pub const FROM_W: u8 = 1;
/// A phone written rz: an [ʐ] that is devoiced after a voiceless consonant
/// and voices nothing before it (Dunaj § 18.1).
pub const FROM_RZ: u8 = 2;

/// One word turned into phones.
#[derive(Clone, Debug, Default)]
pub struct WordPhones {
    pub phones: Vec<Phone>,
    /// Letter index of each phone.
    pub letter: Vec<usize>,
    /// Phone index of each syllable nucleus.
    pub nuclei: Vec<usize>,
    /// The index into `nuclei` of the stressed syllable (`None` only for a
    /// word without a vowel).
    pub stress: Option<usize>,
    /// `FROM_W`, `FROM_RZ` or 0 for each phone.
    pub origin: Vec<u8>,
}

impl WordPhones {
    fn add(&mut self, ph: Ph, letter: usize, nucleus: bool) {
        self.add_from(ph, letter, nucleus, 0);
    }

    fn add_from(&mut self, ph: Ph, letter: usize, nucleus: bool, origin: u8) {
        if nucleus {
            self.nuclei.push(self.phones.len());
        }
        self.letter.push(letter);
        self.origin.push(origin);
        self.phones.push(Phone { ph, nucleus, ..Phone::default() });
    }
}

/// The vowel a letter stands for; `Ph::Sil` for a consonant letter. ą and ę
/// are the oral vowels o and e, whose nasal part `phonemize()` adds.
pub fn vowel(c: char) -> Ph {
    match c {
        'a' => Ph::A,
        'e' | 'ę' => Ph::Eh,
        'i' => Ph::IPl,
        'y' => Ph::Y,
        'o' | 'ą' => Ph::Oh,
        'u' | 'ó' => Ph::U,
        _ => Ph::Sil,
    }
}

/// The consonant a letter stands for by itself; `Ph::Sil` for anything else.
/// The letters of other alphabets that a Polish text may hold are read as the
/// nearest Polish sounds: v as w, č, š, ž, đ as cz, sz, ż, dź; q, read as
/// ku, is a k here.
pub fn consonant(c: char) -> Ph {
    match c {
        'b' => Ph::B,
        'c' => Ph::C,
        'ć' => Ph::Tj,
        'č' => Ph::Ch,
        'd' => Ph::D,
        'đ' => Ph::Dj,
        'f' => Ph::F,
        'g' => Ph::G,
        // h is the voiceless ch (Dunaj § 15: chart and hart sound alike)
        'h' => Ph::H,
        'j' => Ph::J,
        'k' | 'q' => Ph::K,
        'l' => Ph::LPl,
        // ł is the non-syllabic u (Dunaj § 14)
        'ł' => Ph::W,
        'm' => Ph::M,
        'n' => Ph::N,
        'ń' => Ph::NjPl,
        'p' => Ph::P,
        'r' => Ph::R,
        's' => Ph::S,
        'ś' => Ph::SoftS,
        'š' => Ph::Sh,
        't' => Ph::T,
        'v' | 'w' => Ph::V,
        'z' => Ph::Z,
        'ź' => Ph::SoftZ,
        'ż' | 'ž' => Ph::Zh,
        _ => Ph::Sil,
    }
}

fn is_vowel_letter(c: char) -> bool {
    vowel(c) != Ph::Sil
}

/// The syllables of a word: the vowels it is read with (a u read as the
/// glide of auto, euro is none). Polish has no syllabic consonants.
pub fn syllable_count(word: &[char]) -> usize {
    phonemize(word, &[]).nuclei.len()
}

/// The prefixes after which an i is read without a j before it (Dunaj
/// § 4.4: poinformować, zainteresować, reinterpretacja; przy- by RHVoice's
/// Polish rules, `checktrans-tests.ini`: przyimek).
const PREFIXES_BEFORE_I: &[&str] = &["anty", "pra", "pro", "przy", "re", "do", "na", "po", "wy", "za"];

/// A unit of the spelling: one sound, or a sound and the vowel a soft
/// consonant's i stands for.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Unit {
    Consonant(Ph, u8),
    Vowel(Ph),
    /// ą or ę: the oral vowel, its nasal part decided by what follows.
    Nasal(Ph),
    /// The u of au, eu read as a glide.
    Glide,
}

/// Letters to phones for one word. `marks` has the accent marks of each
/// letter (`MARK_STRESS` ...), which win over the rule.
pub fn phonemize(word: &[char], marks: &[u8]) -> WordPhones {
    let units = units(word);
    let mut out = WordPhones::default();
    for (k, &(unit, letter)) in units.iter().enumerate() {
        let next = units.get(k + 1).map(|&(unit, _)| unit);
        match unit {
            Unit::Consonant(Ph::NjPl, 0) if word.get(letter) == Some(&'ń') => soft_n(&mut out, next, letter),
            Unit::Consonant(Ph::N, 0) if matches!(next, Some(Unit::Consonant(Ph::K | Ph::G, _))) => {
                // n before k and g is the velar ŋ: in loans the preferred
                // reading, in native words one of two equal ones (Dunaj
                // § 13: bank, konkurs; panienka, okienko)
                out.add(Ph::Ng, letter, false);
            }
            Unit::Consonant(ph, origin) => out.add_from(ph, letter, false, origin),
            Unit::Vowel(ph) => out.add(ph, letter, true),
            Unit::Glide => out.add(Ph::W, letter, false),
            Unit::Nasal(ph) => {
                out.add(ph, letter, true);
                if let Some(nasal) = nasal_part(word, letter, ph, next) {
                    out.add(nasal, letter, false);
                }
            }
        }
    }

    // The stress: a mark written in the text, or the second syllable from
    // the end
    let marked = (0..out.nuclei.len()).rev().find(|&k| {
        let letter = out.letter[out.nuclei[k]];
        marks.get(letter).is_some_and(|&mark| mark & MARK_STRESS != 0)
    });
    out.stress = marked.or(match out.nuclei.len() {
        0 => None,
        syllables => Some(syllables.saturating_sub(2)),
    });
    soften(word, &mut out);
    out
}

/// Marks the softened consonants (`Phone::palatalized`): l, t and d, an s or
/// z kept hard, and the labials p, b, m, f, w before i or the j an i makes,
/// where Polish softens every consonant (Stolarski 2010, pp. 164-165: always
/// before /i/, and the labial of biały, wieś, fioletowy, pióro before its /j/
/// too; *Encyklopedia języka polskiego* 1991, p. 332: "zmiękczone są s.
/// wargowe: p' b' f' v' m'"; PolFon: [lʲ] lis, [tʲ] tir, gratis; WSJP,
/// *Zasady opracowania* § 2.5: the hard si, zi of loans are softened,
/// [s-inus], [z-ip], not ś, ź); and the soft ń, ś, ź, ć, dź before any
/// vowel, i included (nie, siano, ziemia, ciało, dziadek; nic, siła, zima,
/// cisza, dziki: the tester's "ni, si, zi" of 2026-12-02), whose start the
/// builder shapes as eSpeak NG's Polish does. k, g, ch and r before i are
/// left as they are (the maintainer's scope of 2026-12-02). A j written as j
/// softens nothing (zjazd, odjechać: [zjast], WSJP [odjechać]).
fn soften(word: &[char], out: &mut WordPhones) {
    for k in 0..out.phones.len() {
        let next = out.phones.get(k + 1).map(|phone| phone.ph);
        let i_after = match next {
            Some(Ph::IPl) => true,
            Some(Ph::J) => word.get(out.letter[k + 1]) == Some(&'i'),
            _ => false,
        };
        let softened =
            matches!(out.phones[k].ph, Ph::LPl | Ph::T | Ph::D | Ph::S | Ph::Z | Ph::P | Ph::B | Ph::M | Ph::F | Ph::V)
                && i_after;
        let soft = matches!(out.phones[k].ph, Ph::NjPl | Ph::SoftS | Ph::SoftZ | Ph::Tj | Ph::Dj)
            && next.is_some_and(|ph| ph.is_vowel());
        out.phones[k].palatalized = softened || soft;
    }
}

/// The units of a word's spelling with the letter each begins at.
fn units(word: &[char]) -> Vec<(Unit, usize)> {
    let at = |i: usize| word.get(i).copied().unwrap_or('\0');
    // The letters that are a sound apart from the one before (od-znaka,
    // s-inus): no digraph across them, no softness from their i
    let apart = apart(word);
    let joined = |i: usize| !apart.get(i).copied().unwrap_or(false);
    let mut out: Vec<(Unit, usize)> = Vec::with_capacity(word.len());
    let mut i = 0;
    while i < word.len() {
        let c = word[i];
        if c == '-' {
            i += 1;
            continue;
        }
        // A consonant written with two letters (ch, cz, sz, rz, dz, dż, dź),
        // and dz before the i of softness
        let (ph, size, origin) = match (c, at(i + 1)) {
            _ if !joined(i + 1) => (Ph::Sil, 1, 0),
            ('c', 'h') => (Ph::H, 2, 0),
            ('c', 'z') => (Ph::Ch, 2, 0),
            ('s', 'z') => (Ph::Sh, 2, 0),
            ('r', 'z') => (Ph::Zh, 2, FROM_RZ),
            ('d', 'z') if at(i + 2) == 'i' && joined(i + 2) => (Ph::Dj, 2, 0),
            ('d', 'z') => (Ph::DzPl, 2, 0),
            ('d', 'ż' | 'ž') => (Ph::Dzh, 2, 0),
            ('d', 'ź') => (Ph::Dj, 2, 0),
            _ => (Ph::Sil, 1, 0),
        };
        if ph != Ph::Sil {
            out.push((Unit::Consonant(ph, origin), i));
            i += size;
            if ph == Ph::Dj && c == 'd' && at(i) == 'i' {
                i = soft_i(word, i, &mut out);
            }
            continue;
        }

        // ci, si, zi, ni: the soft consonant, the i its mark before a vowel
        // and a vowel of its own before a consonant (ciało, siano, ziemia,
        // nie; cicho, siwy, zima, nic)
        let soft = match c {
            'c' => Ph::Tj,
            's' => Ph::SoftS,
            'z' => Ph::SoftZ,
            'n' => Ph::NjPl,
            _ => Ph::Sil,
        };
        if soft != Ph::Sil && at(i + 1) == 'i' && joined(i + 1) {
            out.push((Unit::Consonant(soft, 0), i));
            i = soft_i(word, i + 1, &mut out);
            continue;
        }

        match c {
            'ą' | 'ę' => out.push((Unit::Nasal(vowel(c)), i)),
            'i' => {
                let after_consonant = out.last().is_some_and(|&(unit, _)| matches!(unit, Unit::Consonant(..)));
                let after_vowel = out.last().is_some_and(|&(unit, _)| matches!(unit, Unit::Vowel(_) | Unit::Nasal(_)));
                let before_vowel = is_vowel_letter(at(i + 1));
                // RHVoice's Polish rules: the i of klie is a vowel with a j
                // after it (`g2p.foma` `k l i e @-> k l i y e`: klient
                // klijent, WSJP 19328 [klijent]), and an i that keeps the s
                // or z before it hard is a vowel before a vowel too (Bezia
                // [bezia]: `si2`, `zi2` are s i, z i after the i of softness
                // has become j)
                let klie = i >= 2 && word[i - 2] == 'k' && word[i - 1] == 'l' && at(i + 1) == 'e';
                let kept_hard = !joined(i) && matches!(word.get(i.wrapping_sub(1)), Some('s' | 'z'));
                if after_consonant && before_vowel && (klie || kept_hard) {
                    out.push((Unit::Vowel(Ph::IPl), i));
                    if klie {
                        out.push((Unit::Consonant(Ph::J, 0), i));
                    }
                } else if after_consonant && before_vowel {
                    // An i between a consonant and a vowel is a j (Dunaj § 8:
                    // pjasek, bjel, wjosna, mjasto; § 9: bjologja, djeta,
                    // bibljoteka, prjorytet; § 6: arji, Azji, partji), also
                    // after k and g (§ 10 gives kiedy, giełda with a soft k and
                    // g and kjedy, gjełda with a j as equally correct; the
                    // engine has no soft k and g, and without the j kiedy
                    // would be kedy)
                    out.push((Unit::Consonant(Ph::J, 0), i));
                } else {
                    // After a vowel, an i has a j before it (Dunaj § 4.1, 4.2:
                    // moji, aleji, szyji, krojić, bojisko), but not after a
                    // prefix (§ 4.4: poinformować, zaistnieć) nor at the head
                    // of a word (§ 3: igła, ile), and not in the loans in
                    // -izm, -ista and -oid, -uid, read as written first (§ 4.3:
                    // deista, celuloit, druit; WSJP 49955 ateista, 37893
                    // egoizm, 108060 android [andro-id], the j colloquial)
                    let after_prefix = PREFIXES_BEFORE_I
                        .iter()
                        .any(|prefix| prefix.chars().count() == i && prefix.chars().zip(word).all(|(p, &w)| p == w));
                    let loan = matches!((at(i + 1), at(i + 2)), ('z', 'm') | ('s', 't'))
                        || (matches!(word.get(i.wrapping_sub(1)), Some('o' | 'u')) && at(i + 1) == 'd');
                    // Nor after the u of q, read ku-u (RHVoice: quiz k-u-u-i-s),
                    // where an i before a vowel is a j alone (colloquia
                    // k-o-l-o-k-u-u-j-a)
                    let after_q = i >= 2 && word[i - 2] == 'q' && word[i - 1] == 'u';
                    if after_q && before_vowel {
                        out.push((Unit::Consonant(Ph::J, 0), i));
                        i += 1;
                        continue;
                    }
                    if after_vowel && !after_prefix && !loan && !after_q {
                        out.push((Unit::Consonant(Ph::J, 0), i));
                    }
                    out.push((Unit::Vowel(Ph::IPl), i));
                }
            }
            // A u before the a or y that ends the word has a w after it
            // (statua statuwa, statuy statuwy): RHVoice's Polish rules
            // (`g2p.foma` `u a @-> u w a || _ .#.`), the maintainer's answer
            // of 2026-12-02 against WSJP's [stAtua]; also after a or e
            // (Belgraua), where RHVoice has no diphthong
            'u' if i + 2 == word.len() && matches!(at(i + 1), 'a' | 'y') => {
                out.push((Unit::Vowel(Ph::U), i));
                out.push((Unit::Consonant(Ph::W, 0), i));
            }
            'u' if matches!(out.last(), Some(&(Unit::Vowel(Ph::A | Ph::Eh), _)))
                && word.get(i - 1) != Some(&'-')
                && u_is_a_glide(word, i) =>
            {
                out.push((Unit::Glide, i));
            }
            // x before ie is k and ś (RHVoice's Polish rules, `g2p.foma`
            // `x i e @-> k si e`: fixie [fikśe]), as the ksie it stands for
            'x' if at(i + 1) == 'i' && at(i + 2) == 'e' => {
                out.push((Unit::Consonant(Ph::K, 0), i));
                out.push((Unit::Consonant(Ph::SoftS, 0), i));
                i += 1;
            }
            'x' => {
                out.push((Unit::Consonant(Ph::K, 0), i));
                out.push((Unit::Consonant(Ph::S, 0), i));
            }
            // q is ku, its name, also before the u of qu (quad k-u-u-a-d, quiz,
            // Quebec, Iraq): RHVoice's Polish rules (`g2p.foma` `q @-> ku`,
            // `checktrans-tests.ini` quad), the maintainer's answer of
            // 2026-12-02 against WSJP's quiz [kfis] and quad [kład]. The words
            // RHVoice reads with kf, quasi, qui, quo, quorum and aqua-, are
            // entries of `lexicon::HAND_ENTRIES`
            'q' => {
                out.push((Unit::Consonant(Ph::K, 0), i));
                out.push((Unit::Vowel(Ph::U), i));
            }
            c if is_vowel_letter(c) => out.push((Unit::Vowel(vowel(c)), i)),
            // A double consonant letter at the end of a word, which only
            // loans have, is one consonant (WSJP 27831 boss [bos], 13414
            // grill [gril]; Dunaj § 18.2: in a few loans two letters are one
            // consonant)
            c if i + 1 == word.len() && i > 0 && word[i - 1] == c => {}
            c => match consonant(c) {
                Ph::Sil => {}
                Ph::V => out.push((Unit::Consonant(Ph::V, FROM_W), i)),
                ph => out.push((Unit::Consonant(ph, 0), i)),
            },
        }
        i += 1;
    }
    out
}

/// The i after a soft consonant at `i`: its mark alone before a vowel, a j
/// before another i (Dunaj § 6: mańji, Azji), a vowel of its own otherwise.
/// Returns the index after it.
fn soft_i(word: &[char], i: usize, out: &mut Vec<(Unit, usize)>) -> usize {
    match word.get(i + 1) {
        Some('i') => out.push((Unit::Consonant(Ph::J, 0), i)),
        Some(&c) if is_vowel_letter(c) => {}
        _ => out.push((Unit::Vowel(Ph::IPl), i)),
    }
    i + 1
}

/// Whether the u after a or e at `i` is the glide [u̯] of a diphthong.
///
/// In loans au and eu are diphthongs (Dunaj § 5.1: ałto, ałtor, pałza; § 5.2:
/// ełro, nełron, terapełta). They are two vowels where a prefix ends in the
/// a or e (na-uka, za-ufanie, za-ułek; nie-uczciwy, prze-uczony), in laurka,
/// and in faryzeusz, jubileusz, liceum, neutralny (Dunaj § 5.1, 5.2): the
/// words in -eusz and -eum and the stem neutr-.
fn u_is_a_glide(word: &[char], i: usize) -> bool {
    let text: String = word.iter().collect();
    let before: String = word[..i].iter().collect();
    let after: String = word[i + 1..].iter().collect();
    let prefix = ["na", "za", "nie", "prze"].contains(&before.as_str()) && !text.starts_with("naut");
    let two = prefix
        || text.starts_with("laurk")
        || text.starts_with("neutr")
        || (word[i - 1] == 'e' && (after.starts_with("sz") || after == "m"));
    !two
}

/// The nasal part of ą or ę at `letter` (the oral vowel `ph` is already out),
/// by what follows (Dunaj § 1):
///
/// - at the end of a word ą keeps its nasal glide and ę loses it (§ 1.1:
///   a final ę is said as e in careful speech too, as ę only optionally,
///   and in every form it is unnatural);
/// - before a fricative the nasal glide [w̃] (§ 1.2: kęs, wąsik, więzy, wąchać),
///   before ś and ź [j̃] (gęś, gałęzie);
/// - before a stop or an affricate the nasal consonant of its place (§ 1.2
///   a-d: zęby, kąpać; pętać, mądry, więc, ręczny; chęć, sędzia; ręka, mąka);
///   piętnaście, dziewiętnaście and their derivatives have a plain e;
/// - before l and ł the oral vowel alone (§ 1.2: wzięli, wziął).
fn nasal_part(word: &[char], letter: usize, ph: Ph, next: Option<Unit>) -> Option<Ph> {
    let before: String = word[..letter].iter().collect();
    if ph == Ph::Eh
        && (before.ends_with("pi") || before.ends_with("dziewi"))
        && word.get(letter + 1) == Some(&'t')
        && word.get(letter + 2) == Some(&'n')
    {
        return None;
    }
    match next {
        None => (ph == Ph::Oh).then_some(Ph::Wn),
        Some(Unit::Consonant(next, _)) => match next {
            Ph::P | Ph::B => Some(Ph::M),
            Ph::T | Ph::D | Ph::C | Ph::DzPl | Ph::Ch | Ph::Dzh => Some(Ph::N),
            Ph::Tj | Ph::Dj => Some(Ph::NjPl),
            Ph::K | Ph::G => Some(Ph::Ng),
            Ph::SoftS | Ph::SoftZ => Some(Ph::Jn),
            Ph::LPl | Ph::W => None,
            _ => Some(Ph::Wn),
        },
        Some(Unit::Glide) => None,
        Some(_) => Some(Ph::Wn),
    }
}

/// The letter ń before a consonant or at the end of a word (Dunaj § 16): at
/// the end ń (§ 16.1 gives ń and a nasal [j̃] as equal); before a fricative
/// the nasal [j̃] (§ 16.2: kojski, pajszczyzna); before a stop or an affricate
/// j and the nasal consonant of its place (§ 16.3 a: chajmba, kojncowy,
/// bajŋka; b, ń, is as correct).
fn soft_n(out: &mut WordPhones, next: Option<Unit>, letter: usize) {
    let place = match next {
        Some(Unit::Consonant(next, _)) => match next {
            Ph::P | Ph::B => Some(Ph::M),
            Ph::T | Ph::D | Ph::C | Ph::DzPl | Ph::Ch | Ph::Dzh => Some(Ph::N),
            Ph::Tj | Ph::Dj => Some(Ph::NjPl),
            Ph::K | Ph::G => Some(Ph::Ng),
            ph if ph.is_obstruent() || ph == Ph::V => {
                out.add(Ph::Jn, letter, false);
                return;
            }
            _ => None,
        },
        _ => None,
    };
    match place {
        Some(nasal) => {
            out.add(Ph::J, letter, false);
            out.add(nasal, letter, false);
        }
        None => out.add(Ph::NjPl, letter, false),
    }
}

/// The voiceless partner of a Polish obstruent; the phone itself if it has
/// none.
fn voiceless(ph: Ph) -> Ph {
    match ph {
        Ph::B => Ph::P,
        Ph::D => Ph::T,
        Ph::G => Ph::K,
        Ph::Z => Ph::S,
        Ph::Zh => Ph::Sh,
        Ph::SoftZ => Ph::SoftS,
        Ph::DzPl => Ph::C,
        Ph::Dzh => Ph::Ch,
        Ph::Dj => Ph::Tj,
        Ph::V => Ph::F,
        Ph::Gh => Ph::H,
        ph => ph,
    }
}

/// The voiced partner of a Polish obstruent; the phone itself if it has
/// none.
fn voiced(ph: Ph) -> Ph {
    match ph {
        Ph::P => Ph::B,
        Ph::T => Ph::D,
        Ph::K => Ph::G,
        Ph::S => Ph::Z,
        Ph::Sh => Ph::Zh,
        Ph::SoftS => Ph::SoftZ,
        Ph::C => Ph::DzPl,
        Ph::Ch => Ph::Dzh,
        Ph::Tj => Ph::Dj,
        Ph::F => Ph::V,
        Ph::H => Ph::Gh,
        ph => ph,
    }
}

/// Whether a phone takes part in voicing: the obstruents, and the [v] of w.
fn is_obstruent(ph: Ph, origin: u8) -> bool {
    ph.is_obstruent() || (origin & FROM_W != 0 && matches!(ph, Ph::V | Ph::F))
}

fn is_voiced(ph: Ph) -> bool {
    ph.def().voiced
}

/// The voicing of a clause's obstruents (Dunaj § 17, 18.1, 18.3):
///
/// 1. w and rz after a voiceless consonant of their word are voiceless
///    (§ 18.1: kfas, sfat, tfardy, śfiat; pszykro, tszeba, kszywda; of the
///    two readings of w, f is put first and coded);
/// 2. from the end of the clause back, an obstruent takes the voicing of the
///    obstruent after it (§ 18.1: kretka, liczba as lidżba, prośba as
///    proźba), w and rz excepted, which voice nothing; a pause (the end of
///    the clause or a short pause inside it), a vowel or a sonorant at the
///    head of the next word makes the last obstruents of a word voiceless
///    (§ 17: bup, napat, staf, nusz; the same before the next word's vowel
///    or sonorant, the reading of central Poland), also before the sonorants
///    that end the word (§ 18.3: romantysm, bojaśń, jatł, mukł, the readings
///    put first). A word that leans on the next one, a preposition, keeps
///    the voicing of its last consonant before a vowel or sonorant (z ojcem,
///    w oknie, bez okna).
///
/// `origins` holds the `FROM_W` and `FROM_RZ` flags of each word's phones;
/// `leans` whether a word leans on the next one.
///
/// A word marked in `own_end` keeps the voicing of its end whatever the
/// word after it begins with: the letters of an acronym. One marked in
/// `paused` stands after the user's pause between words.
pub fn assimilate(words: &mut [Word], origins: &[Vec<u8>], leans: &[bool], own_end: &[bool], paused: &[bool]) {
    let silent = |from: u8, ph: Ph| from & (FROM_W | FROM_RZ) != 0 && is_voiced(ph);

    // 1. w and rz after a voiceless consonant of their word
    for (word, origin) in words.iter_mut().zip(origins) {
        for k in 1..word.phones.len() {
            let before = word.phones[k - 1].ph;
            let from = origin.get(k).copied().unwrap_or(0);
            if from & (FROM_W | FROM_RZ) != 0 && is_obstruent(before, origin[k - 1]) && !is_voiced(before) {
                word.phones[k].ph = voiceless(word.phones[k].ph);
            }
        }
    }

    // 2. From the end of the clause back. `state` is the voicing the next
    // obstruent to the left takes: Some(true) voiced, Some(false) voiceless,
    // None its own. `head` is the first phone of the word after, `None`
    // where a pause comes first.
    let mut head: Option<(Ph, u8)> = None;
    for wi in (0..words.len()).rev() {
        if words[wi].phones.is_empty() {
            continue;
        }
        let lean = leans.get(wi).copied().unwrap_or(false);
        let mut state = match head {
            _ if own_end.get(wi).copied().unwrap_or(false) => None,
            None => Some(false),
            Some((ph, from)) if is_obstruent(ph, from) && !silent(from, ph) => Some(is_voiced(ph)),
            Some(_) if lean => None,
            Some(_) => Some(false),
        };
        let word = &mut words[wi];
        let origin = &origins[wi];
        // A sonorant at the end of the word lets the word's final voicing
        // reach the obstruent before it (romantysm, jatł)
        let mut trailing = true;
        for k in (0..word.phones.len()).rev() {
            let ph = word.phones[k].ph;
            let from = origin.get(k).copied().unwrap_or(0);
            if !is_obstruent(ph, from) {
                let sonorant = !ph.is_vowel() && ph != Ph::Sil;
                if !(trailing && sonorant) {
                    state = None;
                    trailing = false;
                }
                continue;
            }
            trailing = false;
            if let Some(voice) = state {
                word.phones[k].ph = if voice { voiced(ph) } else { voiceless(ph) };
            }
            let now = word.phones[k].ph;
            // w and rz voice nothing; voiceless, they devoice what is before
            state = if silent(from, now) { None } else { Some(is_voiced(now)) };
        }
        head = if word.break_before || word.item_break || paused.get(wi).copied().unwrap_or(false) {
            None
        } else {
            Some((word.phones[0].ph, origin.first().copied().unwrap_or(0)))
        };
    }
}
