//! Spanish syllables: diphthongs, hiatuses and where a consonant belongs.
//!
//! Sources: RAE/ASALE, *Ortografía de la lengua española* (2010), chapter II,
//! 2.2.2.1-2.2.2.3 (diphthongs, triphthongs, hiatuses) and DPD "diptongo",
//! "hiato", "tilde²" 2, "guion²" 2.6 (tl in one syllable, as in most of
//! America: a·tle·ta).
//!
//! An unstressed i or u beside another vowel is always read in its syllable.
//! Some words are said with a hiatus in parts of America and in Spain
//! (gui·on, cru·el, confi·ar); DPD "guion¹" has the diphthong as normal in
//! Mexico and Central America, and the profile follows that.

use super::phonemize::{Segment, Sound};
use std::cmp::Ordering;

/// What a vowel is in its syllable.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Role {
    Consonant,
    Nucleus,
    /// i or u before the nucleus: bien, cuatro.
    Onglide,
    /// i or u after it: aire, causa.
    Offglide,
}

/// The syllables of a word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(super) struct Syllables {
    pub(super) roles: Vec<Role>,
    /// The first sound of each syllable.
    pub(super) begins: Vec<usize>,
    /// The nucleus of each syllable.
    pub(super) nuclei: Vec<usize>,
}

impl Syllables {
    /// The syllable a sound belongs to.
    pub(super) fn of(&self, sound: usize) -> usize {
        self.begins.iter().rposition(|&begin| begin <= sound).unwrap_or(0)
    }
}

/// Two consonants that begin a syllable together.
pub(super) fn is_onset(first: Sound, second: Sound) -> bool {
    use Sound::{B, D, F, G, K, L, P, T, Tap};
    match second {
        L => matches!(first, P | B | F | K | G | T),
        Tap => matches!(first, P | B | F | K | G | T | D),
        _ => false,
    }
}

/// The roles of one run of vowels without a consonant between them.
fn read_run(run: &[Segment], roles: &mut [Role]) {
    // a, e, o and a closed vowel with its accent are always nuclei.
    for (segment, role) in run.iter().zip(roles.iter_mut()) {
        let nucleus = !segment.sound.is_closed() || segment.acute;
        *role = if nucleus { Role::Nucleus } else { Role::Consonant };
    }
    let n = run.len();
    let mut i = 0;
    while i < n {
        if roles[i] == Role::Nucleus {
            i += 1;
            continue;
        }
        // A group of unaccented closed vowels.
        let end = (i..n).find(|&k| roles[k] == Role::Nucleus).unwrap_or(n);
        let left = i > 0;
        let right = end < n;
        // Two equal vowels are a hiatus: chi·i·ta.
        let twin = |k: usize, other: usize| run[k].sound == run[other].sound;
        match (left, right) {
            (false, false) => {
                let last =
                    if end - i > 1 && run[end - 1].final_y && !twin(end - 2, end - 1) { end - 2 } else { end - 1 };
                for (k, role) in roles.iter_mut().enumerate().take(end).skip(i) {
                    let twin = k > i && twin(k, k - 1) || k + 1 < end && twin(k, k + 1);
                    *role = match k.cmp(&last) {
                        _ if twin => Role::Nucleus,
                        Ordering::Less => Role::Onglide,
                        Ordering::Equal => Role::Nucleus,
                        Ordering::Greater => Role::Offglide,
                    };
                }
            }
            (false, true) => {
                for role in &mut roles[i..end] {
                    *role = Role::Nucleus;
                }
                if !twin(end - 1, end) {
                    roles[end - 1] = Role::Onglide;
                }
            }
            (true, false) => {
                for role in &mut roles[i..end] {
                    *role = Role::Nucleus;
                }
                if !twin(i, i - 1) {
                    roles[i] = Role::Offglide;
                }
            }
            // Between two nuclei: the head of the next syllable (pa·ra·no·ia).
            (true, true) => {
                for role in &mut roles[i..end] {
                    *role = Role::Offglide;
                }
                if !twin(end - 1, end) {
                    roles[end - 1] = Role::Onglide;
                }
            }
        }
        i = end;
    }
}

/// Divides the sounds of a word into syllables.
pub(super) fn syllabify(segments: &[Segment]) -> Syllables {
    let n = segments.len();
    let mut roles = vec![Role::Consonant; n];
    let mut i = 0;
    while i < n {
        if !segments[i].sound.is_vowel() {
            i += 1;
            continue;
        }
        let end = (i..n).find(|&k| !segments[k].sound.is_vowel()).unwrap_or(n);
        read_run(&segments[i..end], &mut roles[i..end]);
        i = end;
    }
    let nuclei: Vec<usize> = (0..n).filter(|&i| roles[i] == Role::Nucleus).collect();
    let mut begins = Vec::with_capacity(nuclei.len());
    for (k, &nucleus) in nuclei.iter().enumerate() {
        if k == 0 {
            begins.push(0);
            continue;
        }
        let previous = nuclei[k - 1];
        let between = previous + 1..nucleus;
        // A boundary the spelling shows: sub·rayar, des·hielo.
        if let Some(at) = between.clone().find(|&i| segments[i].boundary) {
            begins.push(at);
            continue;
        }
        let consonants: Vec<usize> = between.clone().filter(|&i| roles[i] == Role::Consonant).collect();
        begins.push(match consonants[..] {
            [] => between.clone().find(|&i| roles[i] == Role::Onglide).unwrap_or(nucleus),
            [.., first, second] if is_onset(segments[first].sound, segments[second].sound) => first,
            [.., last] => last,
        });
    }
    if nuclei.is_empty() {
        return Syllables { roles, ..Syllables::default() };
    }
    Syllables { roles, begins, nuclei }
}
