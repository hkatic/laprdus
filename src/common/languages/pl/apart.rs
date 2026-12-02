//! Where two letters that the rules of `phonemize` read as one sound are two:
//! a consonant and the i after it that does not soften it (s-inus, z-iścić),
//! and the two letters of dz, dź, dż and rz across the end of a prefix or in
//! a loan (od-znaka, pod-ziemny, bud-żet, zamar-zać).
//!
//! The classes are RHVoice's Polish rules (github.com/RHVoice/polish-src,
//! `g2p.foma`: `processMultigraphs1`, `FlagExceptions`, `Stage2`; and the
//! word list of github.com/RHVoice/Polish, `userdict/src/dict.txt`; LGPL 2.1
//! or later), which the Polish tester wrote with a colleague and gave as the specification
//! (2026-12-02), re-implemented here and narrowed where SGJP's forms showed
//! them catching other words. WSJP gives the reading of a class where it
//! has one, cited by its entry: [z-iścić], [s-inus], [od-znaka],
//! [pod-zbiór], [bud-żet], [zamar-zać]. The noun zip is read with a hard z
//! by the tester's word ("zip stays zip, it does not become źip"); RHVoice
//! softens it with the verb zipać.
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
    // Where a prefix may begin: the head of the word, or after nie- (the
    // negated adjectives and participles: nieodzowny, niezintegrowany)
    let head = if w.has(0, "nie") && word.len() > 5 { 3 } else { 0 };
    let mut mark = |at: usize| {
        if at < out.len() {
            out[at] = true;
        }
    };

    // ---- z before i (I-20) ----
    // At the head of a word (after nie-), zi before a consonant is the
    // prefix z- before a word in i-: z-identyfikować, z-ignorować,
    // z-integrować (WSJP 30103), z-iścić (65243), z-iszczać (65191),
    // Zimbabwe, zin (RHVoice's `Stage2`); but the soft ź of zima and its
    // family (zim, zimny, zimowy, zimie, Zimiński), of the verb zipać,
    // zipnąć, and of the names in zin- (Zinkiewicz, Zińczuk, Zinaida)
    if w.has(head, "zi") && w.consonant(head + 2) && !w.zima(head) && !w.zipac(head) && !w.zin(head) {
        mark(head + 1);
    }
    // bez- and dez- before a word in i- (bez-imienny, WSJP 8361
    // [bez-imjenny]; bez-ideowy, 52666; u-bez-imiennić; dez-iluzja,
    // dez-integracja, 60999), not bezik
    for at in w.each("ezi").into_iter().filter(|&at| at >= 1) {
        let b = at - 1;
        let bez = w.at(b) == 'b' && (b == head || (b == head + 1 && w.at(head) == 'u'));
        let dez = w.at(b) == 'd';
        if (bez || dez) && w.consonant(at + 3) && !(bez && w.at(at + 3) == 'k') {
            mark(at + 2);
        }
    }
    // Loans: nazir, dżazira (not kazirodztwo), mozilla, muezin (WSJP 53187
    // [mu-E-z-in]), muezzin, Zanzibar
    for at in w.each("azir") {
        if at == 0 || w.at(at - 1) != 'k' {
            mark(at + 2);
        }
    }
    for at in w.each("zill") {
        if at == 0 || w.at(at - 1) != 'd' {
            mark(at + 1);
        }
    }
    if let Some(at) = w.find("muezin").or(w.find("muezzin").map(|at| at + 1)) {
        mark(at + 4);
    }
    for at in w.each("nzib") {
        mark(at + 2);
    }
    // roz- before a word in i-: roz-igrany, roz-iskrzony, roz-imać,
    // roz-irytować (not Roziński, Rozicki, Rozik)
    if w.has(head, "rozi") && matches!(w.at(head + 4), 'g' | 'm' | 'n' | 'r' | 's') {
        mark(head + 3);
    }

    // ---- s before i (I-20) ----
    for at in w.each("si") {
        let after = at + 2;
        let hard =
            // sigma, sign, siglum, pleksiglas, designer
            (w.at(after) == 'g' && matches!(w.at(after + 1), 'l' | 'm' | 'n'))
            // sinus (WSJP 77957 [s-inus]), cosinus (90562 [kos-inus]),
            // singiel, Singapur, sinolog (not sina, siny)
            || (w.at(after) == 'n' && (w.at(after + 1) == 'g' || w.has(after + 1, "olo") || w.has(after + 1, "us")))
            // aksis, aksisie, urosepsis, synopsis, sisal (not basista,
            // nosiska, Krzesisław, Sisice)
            || (w.plain_s(after) && (after + 1 == w.len() || (w.has(after + 1, "ie") && after + 3 == w.len())))
            || w.has(after, "sal")
            // eliksir (WSJP 90652 [eliks-ir]), epsilon, ypsilon
            || (at >= 1 && w.at(at - 1) == 'k' && w.at(after) == 'r')
            || (at >= 1 && w.at(at - 1) == 'p' && w.at(after) == 'l')
            // fortissimo, Mississippi, Rossini, a double s after a vowel
            // (not ssie, ssij, wyssij)
            || (at >= 2 && w.at(at - 1) == 's' && w.vowel(at - 2) && after < w.len() && !matches!(w.at(after), 'e' | 'j'))
            // pepsi; sizal
            || (at >= 3 && w.has(at - 3, "pep"))
            || w.has(after, "zal");
        if hard {
            mark(at + 1);
        }
    }
    // At the head of a word: silikon (WSJP 56341 [s-ilikon]), silicon,
    // silikat, silos (56312 [s-ilos]); sim (96526 [s-im]), simlock, Simon,
    // Simpson, Simenon (not Silicki, Simiński, Simonowicz, Simkiewicz)
    let sim = w.has(head, "sim")
        && (head + 3 == w.len()
            || matches!(w.at(head + 3), 'l' | 'm' | 'p' | 's')
            || (w.has(head + 3, "on") && !w.has(head + 5, "ow") && !w.has(head + 5, "iu"))
            || w.has(head + 3, "en"));
    if sim || w.has(head, "silik") || w.has(head, "silico") || w.has(head, "silos") {
        mark(head + 1);
    }

    // ---- dz, dź, dż across a prefix (I-21) ----
    // od- before z: od-znaka (WSJP 31144), od-zew, od-zyskać, nie-od-zowny
    // (not o-dzież, o-dzienie, nor odzwonić, odzwaniać of dzwonić)
    if w.has(head, "odz") && w.at(head + 3) != 'i' && !w.has(head + 3, "won") && !w.has(head + 3, "wan") {
        mark(head + 2);
    }
    // nad- and ponad- before z: nad-zór (WSJP 27318), nad-zwyczajny,
    // nad-zębie, ponad-zakładowy (not na-dzieja, nadzy, Szewardnadze);
    // nad-zerowy
    for at in [head, head + 2] {
        if w.has(at, "nadz")
            && (at == head || w.has(head, "po"))
            && (!matches!(w.at(at + 4), 'e' | 'i' | 'y') || w.has(at + 4, "ero"))
        {
            mark(at + 3);
        }
    }
    // pod- before z: pod-zbiór (WSJP 56513), pod-zespół (28565),
    // pod-zakres, pod-zamcze, pod-zwrotnikowy (not po-dzwonić, po-dzielić)
    for at in w.each("podz") {
        if !matches!(w.at(at + 4), 'i' | 'w') || w.has(at + 4, "wr") {
            mark(at + 3);
        }
    }
    // przed- before z: przed-zawałowy, przed-zamcze, przed-zgonny (not
    // prze-dzwonić, prze-dział)
    if w.has(head, "przedz") && !matches!(w.at(head + 6), 'i' | 'w') {
        mark(head + 5);
    }
    // ... and before ź: pod-ziemny, nad-ziemny, śród-ziemny (WSJP 88508),
    // od-ziębić (122618), pod-ziębić, od-ziomek (103612), pod-ziomek
    // (126300), od-zipnąć, przed-zimie, pod-zimowy, od-ziarniać, pod-ziarno
    // (not po-dzielić, na-dzieja, o-dziać, prze-dział)
    for (prefix, stems) in [
        ("od", &["em", "ęb", "om", "p", "arn"][..]),
        ("pod", &["em", "ęb", "om", "m", "arn"]),
        ("nad", &["em", "arn"]),
        ("przed", &["m"]),
    ] {
        let at = head + prefix.chars().count();
        if w.has(head, prefix) && w.has(at, "zi") && stems.iter().any(|stem| w.has(at + 2, stem)) {
            mark(at);
        }
    }
    // śród- before ź (RHVoice's dict.txt `śród&z*`): śród-ziemny (WSJP
    // 88508), not Śródzie
    if w.has(head, "śródziem") {
        mark(head + 4);
    }
    // ... and before ż: bud-żet (WSJP 38872), od-żywka (36886), pod-żegać
    // (67199), nad-żerka, pod-żółkły, przed-żniwny, skąd-że (not menadżer)
    if w.has(head, "budż") {
        mark(head + 3);
    }
    let odz = if w.has(head, "współ") { head + 5 } else { head };
    if w.has(odz, "odż") && w.vowel(odz + 3) {
        mark(odz + 2);
    }
    if w.has(head, "nadż") {
        mark(head + 3);
    }
    if w.has(head, "przedż") {
        mark(head + 5);
    }
    if w.has(head, "podż") && w.vowel(head + 4) {
        mark(head + 3);
    }
    if let Some(at) = w.find("skądże") {
        mark(at + 4);
    }

    // ---- rz as r and z (I-21) ----
    // The r and z of marznąć, (za)marzać: mar-zli, mar-zł, mar-znie
    // anywhere, and mar-za after a prefix (zamar-zać, WSJP 30712; rozmar-zać,
    // 123355; odmarzać, przymarzać); not the nouns in -marz (kałamarza,
    // Kaczmarza), umarzać, marzanna, marzyć
    for at in w.each("marz") {
        let next = w.at(at + 4);
        let prefixed = || {
            [
                "do", "na", "nad", "o", "ob", "od", "po", "pod", "poza", "poz", "prze", "przy", "roz", "w", "wy", "z",
                "za",
            ]
            .iter()
            .any(|prefix| at == head + prefix.chars().count() && w.has(head, prefix))
        };
        let freeze = matches!(next, 'l' | 'ł' | 'n') || (next == 'a' && at != head && prefixed());
        if freeze {
            mark(at + 3);
        }
    }
    // mier-zić (WSJP 111817), obmier-zły, zmier-zły (not mierzy, nor the
    // names Mierzicki, Mierziączka)
    for at in w.each("mierz") {
        let name = w.has(at + 5, "ic") || w.has(at + 5, "iącz");
        if matches!(w.at(at + 5), 'i' | 'ł') && !name {
            mark(at + 4);
        }
    }
    // erzac, erzatz (not rycerzach, domierzacie)
    for at in w.each("erza") {
        if (w.at(at + 4) == 'c' && !matches!(w.at(at + 5), 'i' | 'h' | 'z')) || w.has(at + 4, "tz") {
            mark(at + 2);
        }
    }
    // super-, hiper-, cyber- before z: superzdrowy, hiperzręczny,
    // cyberzagrożenia (not the locative Superze)
    for prefix in ["superz", "hiperz", "cyberz"] {
        for at in w.each(prefix) {
            if !(w.at(at + 6) == 'e' && at + 7 == w.len()) {
                mark(at + 5);
            }
        }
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

    /// zima and its family at `at`: zim, zima, zimie, zimny, zimowy,
    /// zimówka, Zimiński, Zimecki (RHVoice's `Stage2` and SGJP's names), not
    /// z-imitować, z-immunizować, Zimbabwe, Zimmer.
    fn zima(&self, at: usize) -> bool {
        self.has(at, "zim") && !matches!(self.at(at + 3), 'b' | 'm') && !self.has(at + 3, "it")
    }

    /// The names in zin-, ziń- at `at` (Zinkiewicz, Zinczuk, Zinówko,
    /// Ziniewicz, Zinaida, Zińczuk), soft, as against zin, zinąd and the
    /// verbs z-indeksować, z-infiltrować, z-inkrustować, z-instrumentować,
    /// z-integrować, z-inwentaryzować.
    fn zin(&self, at: usize) -> bool {
        self.has(at, "ziń")
            || (self.has(at, "zin")
                && at + 3 < self.len()
                && !matches!(self.at(at + 3), 'd' | 'f' | 'j' | 's' | 't' | 'w' | 'ą')
                && !self.has(at + 3, "kr"))
    }

    /// The verbs zipać and zipnąć at `at` (zipie, zipał, zipnął), soft, as
    /// against the noun zip (zipa, zipem, zipach), hard. Their locative zipie
    /// is read as the verb.
    fn zipac(&self, at: usize) -> bool {
        self.has(at, "zip")
            && ["ać", "ał", "al", "an", "ią", "ię", "ie", "n"].iter().any(|ending| self.has(at + 3, ending))
    }
}
