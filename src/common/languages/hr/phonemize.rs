//! Letter-to-sound rules of Croatian: the digraphs, the
//! "ije" of the long jat, the syllabic r.

use crate::formant::phones::Ph;
use crate::text::frontend::Word;
use crate::text::frontend::letters::{
    consonant_phone, ends_with, ends_with_any, eq, find, has_at, has_vowel, is_consonant_letter, is_one_of,
    is_syllabic_r, is_vowel_letter, starts_with, tail, vowel_phone,
};
use crate::text::frontend::tokenizer::{phonemize_letter_sound, rewrite_foreign};

/// d + ž across a prefix boundary are two sounds (nadživjeti, podžupan, podžanr, podžbukni).
fn splits_dz(w: &[char], i: usize) -> bool {
    const PREFIXES: [&str; 4] = ["nad", "pod", "od", "pred"];
    const ROOTS: [&str; 10] = ["živ", "žnj", "žup", "žeć", "žet", "žal", "žanr", "žvak", "žbuk", "žarg"];
    PREFIXES.iter().any(|prefix| i + 1 == prefix.len() && starts_with(w, prefix))
        && ROOTS.iter().any(|root| has_at(w, i + 1, root))
}

/// n + j that are not the letter nj (injekcija, injektor, konjunktiv): the pattern
/// and where its n stands.
fn splits_nj(w: &[char], i: usize) -> bool {
    #[rustfmt::skip]
    const PATTERNS: [(&str, usize); 8] = [
        ("injekc", 1), ("injekt", 1), ("injic", 1), ("konjekt", 2), ("konjug", 2), ("konjunk", 2), ("vanjezi", 2),
        ("tanjug", 2),
    ];
    PATTERNS.iter().any(|&(pattern, n_offset)| i >= n_offset && has_at(w, i - n_offset, pattern))
}

/// Whether the letters are nothing but prefixes of verbs, "ne" and "polu"
/// among them: "", "za", "ispro", "neraz".
fn is_prefixes(w: &[char]) -> bool {
    #[rustfmt::skip]
    const PREFIXES: [&str; 27] = [
        "do", "is", "iz", "na", "nad", "ne", "o", "ob", "od", "ot", "po", "pod", "polu", "pre", "preo", "pri", "pro",
        "ras", "raz", "s", "sa", "samo", "u", "us", "uz", "z", "za",
    ];
    // From the end, as in is_verbal_prefix() of verbs.rs: a row of u and s can be cut in
    // very many ways, and a made-up word of forty letters took a second
    let mut prefixes_from = vec![false; w.len() + 1];
    prefixes_from[w.len()] = true;
    for at in (0..w.len()).rev() {
        prefixes_from[at] =
            PREFIXES.iter().any(|prefix| starts_with(&w[at..], prefix) && prefixes_from[at + prefix.len()]);
    }
    prefixes_from[0]
}

/// Whether the "ije" at `i` before a v is jat. Most are not: the surnames in
/// -ijević (Dimitrijević), the adjectives and names in -ijev (litijev,
/// natrijev, Kijev, Matijevac). Jat are cijev, crijevo, lijevo, kolijevka,
/// popijevka, gnijev, prijevod, the gerund in -nijevši (donijevši) and the
/// verbs in -ijevati (zalijevati, sijevati, uspijevati, razumijevati,
/// zahtijevati), known by their root and what may stand before it. The
/// letters of the words were compared with the Hunspell dictionaries of the
/// three languages (ISSUES.md I-123).
fn is_jat_before_v(w: &[char], i: usize) -> bool {
    // The roots whatever stands before them ...
    #[rustfmt::skip]
    const ROOTS: [&str; 23] = [
        "cr", "gr", "zr", "star", "pl", "kl", "žal", "bol", "snabd", "probd", "oskud", "azum", "eum", "sm", "mn",
        "žnj", "ht", "sp", "slavop", "psalmop", "prekor", "privol", "izvol",
    ];
    // ... and those told from a loan (kalijev, radijev, magnezijev,
    // Grigorijev, Prokopijev) by the verb's prefixes
    const PREFIXED_ROOTS: [&str; 10] = ["l", "d", "s", "z", "p", "gor", "um", "sn", "gn", "natp"];
    let (head, rest) = (&w[..i], tail(w, i + 3));
    if starts_with(rest, "vić") {
        return ends_with_any(head, &["cr", "pl"]); // Crijević; plijevićemo
    }
    if starts_with(rest, "vši") {
        return true; // donijevši
    }
    if ends_with(head, "pr") {
        return !ends_with(head, "ipr"); // prijevod, autoprijevoz; Ciprijev
    }
    if ends_with(head, "kol") {
        return ["vk", "vc", "vč"].iter().any(|after| starts_with(rest, after)); // kolijevka; Nikolijev
    }
    // dvocijevni, bescijevni, višecijevni; kalcijev, Lucijev
    if ends_with(head, "c") {
        return eq(head, "c") || ends_with_any(head, &["oc", "sc", "šec"]);
    }
    // The verbs of these have an a after the v: nadijevati, nasmijevati;
    // osmijev, vanadijev
    if ends_with_any(head, &["d", "sm"]) && !starts_with(rest, "va") && !starts_with(rest, "vk") {
        return false;
    }
    if ends_with_any(head, &["krajnjel", "krajnjol", "ultral"]) || (eq(head, "is") && starts_with(rest, "va")) {
        return true;
    }
    ends_with_any(head, &ROOTS)
        || PREFIXED_ROOTS
            .iter()
            .any(|root| ends_with(head, root) && is_prefixes(&head[..head.len() - root.chars().count()]))
}

/// The loans whose "ije" is two syllables before another consonant than those
/// of the rules in `is_ije_diphthong()`: di-je-ce-za, pi-je-tet, Vi-jet-nam,
/// va-ri-je-tet, au-di-jen-ci-ja, ka-ri-jes, and every word formed from dijeta
/// (di-je-ta-lan, di-je-te-ti-čar; ISSUES.md I-141): of dijete, the child, only
/// that form itself has the ije. And the native prijem with its words
/// (pri-jem-ni, pri-jem-nik; I-317), which no ekavian word stands beside.
#[rustfmt::skip]
const LOANS_WITH_IJE: [&str; 53] = [
    "dijecez", "dijego", "dijet", "dijelektr", "pijedestal", "marijehamn", "bijekcij", "mijelin", "mijelit", "mijelij", "mijelo",
    "pijelit", "principijel", "arijel", "torijel", "pijemont", "rekvijem", "tantijem", "empijem", "bakterijemij", "bijenal", "trijenal",
    "ijencij", "alijenac", "higijen", "sapijens", "ficijens", "karijes", "facijes", "fijest", "sijest", "radijest", "multijezič",
    "vijetnam", "varijet", "pijetet", "servijet", "marijet", "tonijet", "fonijet", "julijet", "vilijem", "španijel",
    "icijel", "prijem", "hacijend", "žilijen", "denijel", "gracijel", "henrijet", "đulijet", "žulijet", "harijet",
];

/// The words with the long jat that end like a form of pijem, pijemo or starijeg (ISSUES.md
/// I-317).
#[rustfmt::skip]
const JAT_BEFORE_AN_ENDING: [&str; 13] = [
    "nijem", "nijemo", "gluhonijem", "gluhonijemo", "gluhonijemu", "gluhonijemog", "srijem", "trijem", "osmijeh",
    "podsmijeh", "gluvonijem", "gluvonijemo", "gluvonijemu",
];

/// "ije" as the long reflex of jat is one syllable, [i̯eː] (lijep, mlijeko,
/// vrijeme). It stays two syllables at the end of a word (nije, prije), in
/// verb and comparative endings (pijem, starijeg) and in loans (klijent).
fn is_ije_diphthong(w: &[char], i: usize) -> bool {
    if i == 0 || !is_consonant_letter(w[i - 1]) {
        return false;
    }
    let rest = tail(w, i + 3);
    let Some(&after) = rest.first() else { return false };
    if is_one_of(w, &JAT_BEFORE_AN_ENDING) {
        return true;
    }
    if is_vowel_letter(after) || is_one_of(rest, &["m", "š", "mo"]) {
        return false;
    }
    if eq(rest, "te") {
        // and of prijetiti, primijetiti: prijete, primijete; donijete, iznijete
        // not of a name (Marije Antonijete)
        return ends_with(w, "nijete") && !ends_with(w, "tonijete")
            || is_one_of(
                w,
                &["dijete", "svijete", "cvijete", "prijete", "zaprijete", "priprijete", "primijete", "zamijete"],
            );
    }
    // starijeg; čijeg, čijemu
    if is_one_of(rest, &["g", "ga", "mu", "h"]) && (has_vowel(&w[..i]) || w[i - 1] == 'č') {
        return false;
    }
    if starts_with(rest, "nt") {
        return false;
    }
    // The inserted a of G plural pacìjenātā removes the -nt- cue above,
    // but i-je remains two syllables just as in pacijent and pacijentima;
    // so in ambijènata (the accent queue of 22 December 2026), klijenata
    if eq(rest, "nata") {
        return false;
    }
    if after == 'v' {
        return is_jat_before_v(w, i);
    }
    if LOANS_WITH_IJE.iter().any(|loan| find(w, loan).is_some()) {
        return false;
    }
    // The loans in -ier (ka-ri-jé-ra, pre-mì-jer, ba-ri-jé-ra, ho-te-lì-jer,
    // in-te-rì-jer, ho-te-li-jer-ski) and the Greek hiero- (hi-je-ràr-hi-ja):
    // "ije" before r is jat only in zvijer, pomijerati and after the
    // prefixes prije-, poslije- (prijeratni)
    if after == 'r'
        && find(w, "zvijer").is_none()
        && !starts_with(w, "pomijer")
        && !starts_with(w, "prije")
        && !starts_with(w, "poslije")
    {
        return false;
    }
    if starts_with(w, "hijen") {
        return false;
    }
    // The Hebrew names in -el (Dà-ni-jel, Gà-bri-jel), not jat
    if starts_with(w, "danijel") || starts_with(w, "gabrijel") {
        return false;
    }
    // ni- before jedan (nijèdan, nijèdna, nijèdanput), no jat: the long ije
    // had made it "njédan" (ISSUES.md I-44). The jat words in nij- (nijem,
    // nijekati) do not go on with -ed
    if starts_with(w, "nijed") {
        return false;
    }
    // The passive participles of biti 'hit' and piti (obìjen, ubìjen, sùzbijen,
    // popìjen, ìspijen) have separate i and e: no jat goes on with -bijen or
    // -pijen, and bijel and bijedan keep theirs.
    if matches!(w[i - 1], 'b' | 'p') && after == 'n' {
        return false;
    }
    // The passive participles of viti, whatever stands before them (razvìjen,
    // sàvijen, òbavijen, najrazvijeniji, novorazvijen): vi-jen, not jat, which
    // is the wreath, vijenac, and prvijenac. Until 2026-12-29 they were known
    // by a list of prefixes without oba and naj (ISSUES.md I-317)
    if w[i - 1] == 'v' && after == 'n' {
        return ["nac", "nc", "nč"].iter().any(|after| starts_with(rest, after));
    }
    true
}

/// The phones of a word, with the letter each comes from and the syllable
/// nuclei.
pub fn phonemize(word: &mut Word) {
    if word.letter_sound {
        return phonemize_letter_sound(word);
    }
    rewrite_foreign(word);
    let w = std::mem::take(&mut word.w);
    let mut i = 0;
    while i < w.len() {
        let c = w[i];
        let next = w.get(i + 1).copied().unwrap_or('\0');
        if c == 'd' && next == 'ž' && !splits_dz(&w, i) {
            word.add_phone(Ph::Dzh, i, false);
            i += 1;
        } else if c == 'l' && next == 'j' {
            word.add_phone(Ph::Lj, i, false);
            i += 1;
        } else if c == 'n' && next == 'j' && !splits_nj(&w, i) {
            word.add_phone(Ph::Nj, i, false);
            i += 1;
        } else if c == 'i' && next == 'j' && w.get(i + 2) == Some(&'e') && is_ije_diphthong(&w, i) {
            word.add_phone(Ph::J, i, false);
            if let Some(glide) = word.phones.last_mut() {
                glide.short_glide = true;
            }
            word.add_phone(Ph::E, i + 2, true);
            if let Some(vowel) = word.phones.last_mut() {
                vowel.is_long = true;
            }
            // Accent marks may sit on either vowel letter of the digraph.
            if let Some(mark) = word.marks.get_mut(i).map(std::mem::take)
                && let Some(to) = word.marks.get_mut(i + 2)
            {
                *to |= mark;
            }
            i += 2;
        } else if is_vowel_letter(c) {
            word.add_phone(vowel_phone(c), i, true);
        } else if c == 'r' && is_syllabic_r(&w, i) {
            word.add_phone(Ph::Schwa, i, true);
            for ph in [Ph::R, Ph::Schwa] {
                word.add_phone(ph, i, false);
                if let Some(part) = word.phones.last_mut() {
                    part.nucleus_tail = true;
                }
            }
        } else if (c == 'l' || c == 'n')
            && i + 1 == w.len()
            && i > 0
            && is_consonant_letter(w[i - 1])
            && !matches!(w[i - 1], 'r' | 'l' | 'j' | 'n' | 'h')
        {
            // Syllabic l/n at the end of loans: bicikl, ansambl, njutn; not
            // John, Rehn, Kohl, Mann, Bonn (ISSUES.md I-321).
            word.add_phone(Ph::Schwa, i, true);
            word.add_phone(consonant_phone(c), i, false);
        } else {
            let ph = consonant_phone(c);
            if ph != Ph::Sil {
                word.add_phone(ph, i, false);
            }
        }
        i += 1;
    }
    word.w = w;
}

/// The number of syllables the rules give a spelling.
pub fn syllable_count(w: &[char]) -> usize {
    let mut probe = Word::new(w);
    phonemize(&mut probe);
    probe.nuclei.len()
}
