//! Where two letters that the rules of `phonemize` read as one sound are two:
//! a consonant and the i after it that does not soften it (s-inus, z-iścić),
//! and the two letters of dz, dź, dż and rz across the end of a prefix or in
//! a loan (od-znaka, pod-ziemny, bud-żet, zamar-zać).
//!
//! The classes are RHVoice's Polish rules (github.com/RHVoice/polish-src,
//! `g2p.foma`: `processMultigraphs1`, `processMultigraphs2`,
//! `FlagExceptions`, `Stage2`; and the word list of github.com/RHVoice/Polish,
//! `userdict/src/dict.txt`; LGPL 2.1 or later), which the Polish tester wrote
//! with a colleague and gave as the specification (2026-12-02),
//! re-implemented here with their contexts as RHVoice writes them: the
//! maintainer's answer of 2026-12-02 ("for now, apply the rules from
//! RHVoice") took back the narrowing of the first port, where SGJP's forms
//! showed a pattern catching other words (nasilicie, Silicki, wyssij,
//! Krzesisław, marksizuj, Kaczmarza, Zinkiewicz, Simiński, Roziński). Checked
//! against RHVoice itself: its rules compiled with foma and applied to every
//! SGJP form with a letter they decide.
//!
//! Beyond RHVoice's contexts: three families whose WSJP entries read a
//! prefix apart where RHVoice has no rule, pod-zbiór (WSJP 56513), od-ziębić
//! (122618) and pod-ziomek (126300); and the noun zip with a hard z, by the
//! tester's word ("zip stays zip, it does not become źip"), where RHVoice
//! softens every zip- with the verbs zipać and zipnąć, whose ź stays (the
//! names Zipf, Zipper and Zipser are hard with the noun).
//!
//! A word the classes read wrong goes into the lexicon (`lexicon.rs`), whose
//! `-` notation says the same for one word.

/// `true` at each letter of `word` (small letters) that is a sound apart
/// from the letter before it.
pub fn apart(word: &[char]) -> Vec<bool> {
    let mut out = vec![false; word.len()];
    if word.len() < 3 {
        return out;
    }
    let w = Letters(word);
    let mut mark = |at: usize| {
        if at < out.len() {
            out[at] = true;
        }
    };
    // RHVoice's `.#. (n i e)`: the head of the word, or after nie
    let after_nie = |text: &str| -> Option<usize> {
        if w.has(0, text) {
            Some(0)
        } else if w.has(0, "nie") && w.has(3, text) {
            Some(3)
        } else {
            None
        }
    };

    // ---- rz as r and z (I-21; `processMultigraphs1`, `2`) ----
    // ma-rz before a, l, ł, n, ń: zamar-zać (WSJP 30712), mar-zli, mar-znąć;
    // not before a in kałamarza, karczmarza, kramarza, rymarza, dymarza,
    // komarza (przekomarzać), umarza, marzanna, marzanowaty
    for at in w.each("marz") {
        let melts = match w.at(at + 4) {
            'l' | 'ł' | 'n' | 'ń' => true,
            'a' => {
                !(w.before(at, "u")
                    || w.before(at, "dy")
                    || w.before(at, "kała")
                    || w.before(at, "karcz")
                    || w.before(at, "kra")
                    || w.before(at, "ko")
                    || w.before(at, "ry")
                    || w.has(at + 4, "ann")
                    || w.has(at + 4, "ano"))
            }
            _ => false,
        };
        if melts {
            mark(at + 3);
        }
    }
    // mier-zi, mier-zł: mierzić (WSJP 111817), obmierzły (111815), not
    // mierzy
    for at in w.each("mierz") {
        if matches!(w.at(at + 5), 'i' | 'ł') {
            mark(at + 4);
        }
    }
    // erzac (not rycerzach, domierzacie), erzatz
    for at in w.each("erza") {
        let c = w.at(at + 4) == 'c' && !matches!(w.at(at + 5), 'h' | 'z' | 'i');
        if c || w.has(at + 4, "tz") {
            mark(at + 2);
        }
    }
    // super-, hiper-, cyber- before z: superzdrowy, hiperzręczny,
    // cyberzagrożenia
    for prefix in ["superz", "hiperz", "cyberz"] {
        for at in w.each(prefix) {
            mark(at + 5);
        }
    }

    // ---- dż as d and ż (I-21; `processMultigraphs1`, dict.txt) ----
    for at in w.each("dż") {
        let z = at + 1;
        let after = w.at(z + 1);
        // bud-że (budżet, WSJP 38872)
        let bud = w.before(at, "bu") && after == 'e';
        // nad-żarty, nad-żerka, pod-żartować (not menadżer)
        let ar = (w.before(at, "na") || w.before(at, "po"))
            && matches!(after, 'a' | 'e')
            && w.at(z + 2) == 'r'
            && !w.before(at, "mena");
        // pod-żółkły, pod-żegać (WSJP 67199), pod-żyrować
        let po = w.before(at, "po") && matches!(after, 'a' | 'e' | 'u' | 'ó' | 'y');
        if bud || ar || po {
            mark(z);
        }
    }
    // od-żywka (WSJP 36886), od-żałować, nie-od-żałowany, współ-od-żywiony
    for head in ["odż", "nieodż", "współodż", "niewspółodż"] {
        let len = head.chars().count();
        if w.has(0, head) && w.vowel(len) {
            mark(len - 1);
        }
    }
    // dict.txt nad&ż*, skąd&że
    if w.has(0, "nadż") {
        mark(3);
    }
    if w.0 == ['s', 'k', 'ą', 'd', 'ż', 'e'] {
        mark(4);
    }

    // ---- dz as d and z (I-21; `FlagExceptions`, `Stage2`, dict.txt) ----
    // od- before z: od-znaka (WSJP 31144), od-zew, od-zyskać, od-zwonić,
    // nie-od-zowny (not o-dzież, o-dzienie)
    if let Some(head) = after_nie("odz")
        && head + 3 < w.len()
        && w.at(head + 3) != 'i'
    {
        mark(head + 2);
    }
    // nad- before z: nad-zór (WSJP 27318), nad-zwyczajny, ponad-zakładowy,
    // nad-zerowy (not na-dzieja, nadzy, Szewardnadze)
    for at in w.each("nadz") {
        let next = w.at(at + 4);
        if (at + 4 < w.len() && !matches!(next, 'e' | 'i' | 'y')) || w.has(at + 4, "ero") {
            mark(at + 3);
        }
    }
    // pod- before z: pod-zakres, pod-zamcze, pod-zwrotnikowy, pod-zespół
    // (WSJP 28565); pod-zbiór (WSJP 56513), beyond RHVoice's rules
    for at in w.each("podz") {
        let rest = at + 4;
        if w.has(rest, "ak") || w.has(rest, "am") || w.has(rest, "wr") || w.at(rest) == 'e' || w.at(rest) == 'b' {
            mark(at + 3);
        }
    }
    // dict.txt przed&zawał*: przed-zawałowy
    if w.has(0, "przedzawał") {
        mark(5);
    }
    // dict.txt śród&z*: śród-ziemny (WSJP 88508), śród-zimie
    if w.has(0, "śródz") {
        mark(4);
    }

    // ---- dzi as d and zi (I-21; `FlagExceptions`) ----
    // od-ziomek (WSJP 103612), od-zipnąć, pod-ziemny, nie-pod-ziemny,
    // nad-ziemny, pod-ziębić; od-ziębić (WSJP 122618) and pod-ziomek
    // (126300), beyond RHVoice's rules
    if w.has(0, "odzio") || w.has(0, "odzip") {
        mark(2);
    }
    for stem in ["podziem", "podzięb", "odzięb", "podziom"] {
        if let Some(head) = after_nie(stem) {
            mark(head + stem.chars().count() - 4);
        }
    }
    for at in w.each("nadziem") {
        mark(at + 3);
    }

    // ---- s before i (I-20; `FlagExceptions`, dict.txt in the lexicon) ----
    for at in w.each("si") {
        let after = at + 2;
        let before = |c: char| at >= 1 && w.at(at - 1) == c;
        let hard =
            // sigma, sign, siglum, pleksiglas, designer
            (w.at(after) == 'g' && matches!(w.at(after + 1), 'l' | 'm' | 'n'))
            // silikon (WSJP 56341 [s-ilikon]), silicon, nasilicie
            || (w.has(after, "li") && (w.at(after + 2) == 'k' || w.c(after + 2)))
            // sinus (WSJP 77957 [s-inus]), cosinus, singiel, sinolog (not
            // sina, siny)
            || (w.at(after) == 'n' && (w.at(after + 1) == 'g' || w.has(after + 1, "olo") || w.has(after + 1, "us")))
            // aksis, aksisie, Krzesisław (not basista, nosiska)
            || (w.plain_s(after) && !matches!(w.at(after + 1), 't' | 'k'))
            // eliksir (WSJP 90652 [eliks-ir]), epsilon, ypsilon; the r a
            // sound of its own, not of rz (RHVoice makes rz one sound first:
            // the locative eliksirze keeps ś there, `wsjp.txt` reads it hard)
            || (before('k') && w.at(after) == 'r' && w.at(after + 1) != 'z')
            || (before('p') && w.at(after) == 'l')
            // fortissimo, wyssij (not ssie)
            || (before('s') && after < w.len() && w.at(after) != 'e')
            // pepsi
            || (at >= 3 && w.has(at - 3, "pep"))
            // sim at the head of a word (WSJP 96526 [s-im])
            || (at == 0 && w.at(2) == 'm')
            // sizal, marksizuj (not bruksizm, psiząb, marksizować)
            || (w.at(after) == 'z' && after + 1 < w.len() && !matches!(w.at(after + 1), 'ą' | 'm' | 'o'));
        if hard {
            mark(at + 1);
        }
    }

    // ---- z before i (I-20; `FlagExceptions`, `Stage2`) ----
    // At the head of a word, zi before a consonant is the prefix z- before
    // a word in i-: z-identyfikować, z-ignorować, z-integrować (WSJP
    // 30103), z-iścić (65243), Zimbabwe, zin, Zinkiewicz; but the soft ź of
    // zim before a vowel or n (zima, zimny, zimie, Zimiński, zimowy) and of
    // the verb zipać, zipnąć
    if w.has(0, "zi") && w.consonant(2) && !w.zima(0) && !w.zipac(0) {
        mark(1);
    }
    // After nie: niezidentyfikowany, niezilustrowany, niezintegrowany
    if w.has(0, "niezi") && matches!(w.at(5), 'd' | 'l' | 'n') {
        mark(4);
    }
    // bez- before a word in i- (bez-imienny, WSJP 8361 [bez-imjenny];
    // bez-ideowy, 52666; u-bez-imiennić, nie-bez-imienny), not bezik
    for head in [0, 1, 3] {
        let prefix = match head {
            0 => true,
            1 => w.at(0) == 'u',
            _ => w.has(0, "nie"),
        };
        if prefix && w.has(head, "bezi") && head + 4 < w.len() && w.at(head + 4) != 'k' {
            mark(head + 3);
        }
    }
    // dez- before a word in i-: dez-iluzja, dez-integracja (WSJP 60999),
    // dez-informacja (not artrodezie)
    for at in w.each("dezi") {
        if at + 4 < w.len() && w.at(at + 4) != 'e' {
            mark(at + 3);
        }
    }
    // Loans: nazir, dżazira (not kazirodztwo), mozilla (not godzilla, whose
    // dz is one sound), muezin (WSJP 53187 [mu-E-z-in]), muezzin, Zanzibar
    for at in w.each("azir") {
        if at >= 1 && w.at(at - 1) != 'k' {
            mark(at + 2);
        }
    }
    for at in w.each("zill") {
        if at == 0 || !matches!(w.at(at - 1), 'c' | 'd' | 'r' | 's') {
            mark(at + 1);
        }
    }
    if let Some(at) = w.find("muezin").or(w.find("muezzin").map(|at| at + 1)) {
        mark(at + 4);
    }
    for at in w.each("nzib") {
        mark(at + 2);
    }
    // roz- before a word in i-: roz-igrany, roz-iskrzony, Roziński
    if let Some(head) = after_nie("rozi") {
        mark(head + 3);
    }
    out
}

/// A word's letters, with the questions the classes ask of them.
struct Letters<'a>(&'a [char]);

impl Letters<'_> {
    fn len(&self) -> usize {
        self.0.len()
    }

    /// The letter at `at`, or `'\0'` past the end.
    fn at(&self, at: usize) -> char {
        self.0.get(at).copied().unwrap_or('\0')
    }

    /// Whether the letters at `at` are `text`.
    fn has(&self, at: usize, text: &str) -> bool {
        (at..).zip(text.chars()).all(|(k, c)| self.0.get(k) == Some(&c))
    }

    /// Whether the letters just before `at` are `text`.
    fn before(&self, at: usize, text: &str) -> bool {
        let len = text.chars().count();
        at >= len && self.has(at - len, text)
    }

    /// Where `text` begins, the first time.
    fn find(&self, text: &str) -> Option<usize> {
        (0..self.0.len()).find(|&at| self.has(at, text))
    }

    /// Every place `text` begins.
    fn each(&self, text: &str) -> Vec<usize> {
        (0..self.0.len()).filter(|&at| self.has(at, text)).collect()
    }

    fn vowel(&self, at: usize) -> bool {
        matches!(self.at(at), 'a' | 'ą' | 'e' | 'ę' | 'i' | 'o' | 'ó' | 'u' | 'y')
    }

    /// A consonant letter at `at` (not the end of the word, not a vowel).
    fn consonant(&self, at: usize) -> bool {
        at < self.0.len() && self.at(at).is_alphabetic() && !self.vowel(at)
    }

    /// An s that is no part of sz.
    fn plain_s(&self, at: usize) -> bool {
        self.at(at) == 's' && self.at(at + 1) != 'z'
    }

    /// A c that is the sound c, no part of ch or cz.
    fn c(&self, at: usize) -> bool {
        self.at(at) == 'c' && !matches!(self.at(at + 1), 'h' | 'z')
    }

    /// zim at `at` with the soft ź RHVoice gives it (`Stage2`): at the end,
    /// or before a vowel or n (zim, zima, zimą, zimę, zimie, zimny, zimowy,
    /// zimówka, Zimiński), not before another letter (z-imitować keeps the
    /// ź too, Zimecki and Zimbabwe a hard z).
    fn zima(&self, at: usize) -> bool {
        self.has(at, "zim")
            && (at + 3 == self.len() || matches!(self.at(at + 3), 'a' | 'ą' | 'ę' | 'i' | 'n' | 'o' | 'ó' | 'u' | 'y'))
    }

    /// The verbs zipać and zipnąć at `at` (zipie, zipał, zipań, zipcie,
    /// zipmy, zipnął: every form SGJP gives them but the imperative zip),
    /// soft, as RHVoice reads them, against the noun zip, hard by the
    /// tester's word, and the names Zipf, Zipper, Zipser. The noun's
    /// locative zipie is read as the verb.
    fn zipac(&self, at: usize) -> bool {
        self.has(at, "zip")
            && ["ać", "ał", "al", "an", "ań", "ią", "ię", "ie", "n", "cie", "my"]
                .iter()
                .any(|ending| self.has(at + 3, ending))
    }
}
