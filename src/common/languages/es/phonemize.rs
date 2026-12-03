//! Spanish spelling to sounds, one word at a time.
//!
//! Sources: RAE/ASALE, *Diccionario panhispánico de dudas* (DPD, 2nd edition,
//! online), the entry of each letter, named at its rule (read on
//! `temporalweb.asale.org`, December 2026). The profile is the one those
//! entries give for most of America: *seseo* (c before e and i, z and s are
//! one /s/; "seseo"), *yeísmo* (ll is y; "yeísmo"), b and v one /b/ ("v").
//!
//! What a sound becomes among its neighbours (the stop or the approximant of
//! b, d, g; the place of a nasal; the stop or the continuant of y) is decided
//! over the whole breath group in `allophones.rs`, not here.

/// A sound as the spelling gives it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Sound {
    A,
    E,
    I,
    O,
    U,
    P,
    T,
    K,
    B,
    D,
    G,
    /// y, ll, and i before a vowel at the head of a syllable.
    Ye,
    Ch,
    F,
    S,
    X,
    M,
    N,
    Ny,
    L,
    /// The tap of *pero*.
    Tap,
    /// The trill of *perro*.
    Trill,
    /// hu before a vowel at the head of a syllable, and w.
    W,
}

impl Sound {
    pub(super) fn is_vowel(self) -> bool {
        matches!(self, Self::A | Self::E | Self::I | Self::O | Self::U)
    }

    /// i and u, the closed vowels, which may be the glide of a diphthong.
    pub(super) fn is_closed(self) -> bool {
        matches!(self, Self::I | Self::U)
    }
}

/// One sound of a word.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Segment {
    pub(super) sound: Sound,
    /// The letter it comes from.
    pub(super) letter: usize,
    /// Written with an acute accent (á, é, í, ó, ú, ý).
    pub(super) acute: bool,
    /// The last letter y, which closes a diphthong (muy, rey, Uruguay).
    pub(super) final_y: bool,
    /// A syllable begins here whatever the consonants around it are
    /// (sub·rayar, des·hielo).
    pub(super) boundary: bool,
}

/// A lowercase letter without its accent, and whether the accent is the
/// acute. ü and ñ are letters of their own here.
pub(super) fn plain(c: char) -> (char, bool) {
    match c {
        'á' => ('a', true),
        'é' => ('e', true),
        'í' => ('i', true),
        'ó' => ('o', true),
        'ú' => ('u', true),
        'ý' => ('y', true),
        // Letters of other languages, read by the letter under the mark.
        'à' | 'â' | 'ä' | 'ã' | 'å' | 'ā' | 'ă' | 'ą' => ('a', false),
        'è' | 'ê' | 'ë' | 'ē' | 'ė' | 'ę' | 'ě' => ('e', false),
        'ì' | 'î' | 'ï' | 'ī' | 'į' | 'ı' => ('i', false),
        'ò' | 'ô' | 'ö' | 'õ' | 'ø' | 'ō' | 'ő' => ('o', false),
        'ù' | 'û' | 'ū' | 'ů' | 'ű' | 'ų' => ('u', false),
        'ÿ' => ('y', false),
        'ç' | 'ś' | 'š' | 'ş' | 'ș' | 'ß' => ('s', false),
        'ź' | 'ż' | 'ž' => ('z', false),
        'ď' | 'đ' | 'ð' => ('d', false),
        'ğ' => ('g', false),
        'ł' | 'ľ' | 'ĺ' => ('l', false),
        'ň' | 'ń' => ('ñ', false),
        'ř' | 'ŕ' => ('r', false),
        'ť' | 'ț' | 'ţ' | 'þ' => ('t', false),
        'č' | 'ć' => ('č', false),
        c => (c, false),
    }
}

/// A vowel letter of a folded word; y is one only where the rule says so.
pub(super) fn is_vowel_letter(c: char) -> bool {
    matches!(c, 'a' | 'e' | 'i' | 'o' | 'u' | 'ü')
}

fn is_front(c: Option<char>) -> bool {
    matches!(c, Some('e' | 'i'))
}

fn starts_with(w: &[char], part: &str) -> bool {
    let mut letters = w.iter();
    part.chars().all(|c| letters.next() == Some(&c))
}

/// Words (or their beginnings) whose x is /x/: the names DPD "x" 3 and 4a
/// lists, with their derivatives (México [méjiko], Oaxaca, Texas, Ximena).
const X_IS_J: &[&str] = &["mexic", "oaxac", "oaxaqueñ", "texas", "texan", "ximen", "mexia", "xiote", "xavier"];
/// Words whose x is a simple /s/: DPD "x" 2a (auxiliar, exacto and their
/// families) and 4c (Tlaxcala).
const X_IS_S: &[&str] = &["auxili", "exact", "inexact", "tlaxcal", "tlaxcalt"];
/// A word that begins with x keeps its /s/ after a prefix: antixenófobo,
/// megaxilófono, minixeroteca (DPD "x" 2b).
const X_AFTER_PREFIX: &[&str] = &["xenof", "xilof", "xerotec"];
/// Words of other languages whose h is said as j: DPD "h" 2 (haiku, hámster,
/// Hawái, Hegel ...) and Hollywood, DPD "w" 2b.
const H_IS_J: &[&str] = &["dirham", "hachis", "haiku", "hamster", "handicap", "hawai", "hegel", "hollywood", "jihad"];
/// w as /b/: names of Visigothic, German and Slavic origin (DPD "w" 2a).
const W_IS_B: &[&str] = &["wamba", "witiza", "wolfram", "wagner", "weimar", "kowalski", "weyden"];
/// Prefix and base kept apart, so that the r is a trill: DPD "r" 2a
/// (abrogar, subrayar, ciudadrealeño), and the same sub- in subrogar,
/// subregión, subrutina; with the place of the r.
const R_AFTER_PREFIX: &[(&str, usize)] = &[
    ("abrog", 2),
    ("subray", 3),
    ("subrog", 3),
    ("subregi", 3),
    ("subrutin", 3),
    ("ciudadreal", 6),
    ("postromantic", 4),
];

/// Whether a word ends in the -ng (or -ngs) of other languages, whose g is
/// silent.
pub(super) fn ends_in_ng(w: &[char]) -> bool {
    let w = w.strip_suffix(&['s']).unwrap_or(w);
    w.len() > 2 && w.ends_with(&['n', 'g'])
}

/// The sounds of a word written in small letters.
#[allow(clippy::too_many_lines)]
pub(super) fn segments(word: &[char]) -> Vec<Segment> {
    let folded: Vec<(char, bool)> = word.iter().map(|&c| plain(c)).collect();
    let w: Vec<char> = folded.iter().map(|&(c, _)| c).collect();
    let at = |i: usize| w.get(i).copied();
    let is_vowel_at = |i: usize| at(i).is_some_and(is_vowel_letter);
    let acute_at = |i: usize| folded.get(i).is_some_and(|&(_, acute)| acute);
    let one_of = |list: &[&str]| list.iter().any(|part| starts_with(&w, part));
    let n = w.len();

    let mut out: Vec<Segment> = Vec::with_capacity(n + 2);
    let mut i = 0;
    // A syllable begins at the next sound (after a silent h that follows a
    // consonant: des·hielo).
    let mut boundary = false;
    while i < n {
        let c = w[i];
        let letter = i;
        let next = at(i + 1);
        let mut sounds: [Option<Sound>; 2] = [None; 2];
        let mut used = 1;
        let mut final_y = false;
        // At the head of a syllable for i and u before a vowel: the head of
        // the word, or after an h.
        let opens = i == 0
            || w[i - 1] == 'h' && !(i >= 2 && matches!(w[i - 2], 'c' | 's' | 't' | 'p'))
            || i >= 2 && w[i - 1] == 'h' && starts_with(&w, "desh");
        match c {
            'a' => sounds[0] = Some(Sound::A),
            'e' => sounds[0] = Some(Sound::E),
            'o' => sounds[0] = Some(Sound::O),
            // DPD "i" 3, "h" 4: iota [yóta], hielo [yélo], deshierbar
            // [desyerbár].
            'i' if opens && !acute_at(i) && matches!(next, Some('a' | 'e' | 'o')) => {
                sounds[0] = Some(Sound::Ye);
                boundary = boundary || i > 0;
            }
            'i' => sounds[0] = Some(Sound::I),
            // DPD "u" 2, "h" 3: huevo, ahuecar, deshuesar, parihuela: a
            // consonantal glide at the head of the syllable.
            'u' if opens && !acute_at(i) && matches!(next, Some('a' | 'e' | 'i' | 'o')) => {
                sounds[0] = Some(Sound::W);
                boundary = boundary || i > 0;
            }
            'u' | 'ü' => sounds[0] = Some(Sound::U),
            // DPD "y" 2.1 and 2.2: a consonant before a vowel, the vowel i
            // elsewhere (the conjunction, muy, Goytisolo, voyme).
            'y' if is_vowel_at(i + 1) => sounds[0] = Some(Sound::Ye),
            'y' => {
                sounds[0] = Some(Sound::I);
                final_y = i + 1 == n;
            }
            'b' => sounds[0] = Some(Sound::B),
            // DPD "v" 3 and 4: as b; [f] at the end of a word (molotov).
            'v' => sounds[0] = Some(if i + 1 == n && n > 2 { Sound::F } else { Sound::B }),
            'č' => sounds[0] = Some(Sound::Ch),
            'c' if next == Some('h') => {
                sounds[0] = Some(Sound::Ch);
                used = 2;
            }
            // cn- (DPD "c" 3), ck, cz.
            'c' if i == 0 && next == Some('n') => {}
            'c' if matches!(next, Some('k' | 'z')) => {}
            'c' => sounds[0] = Some(if is_front(next) { Sound::S } else { Sound::K }),
            'd' => sounds[0] = Some(Sound::D),
            'f' => sounds[0] = Some(Sound::F),
            // gn- (DPD "g" 2.1.3): gnomo [nómo].
            'g' if i == 0 && next == Some('n') => {}
            'g' if next == Some('u') && is_front(at(i + 2)) && !acute_at(i + 1) => {
                sounds[0] = Some(Sound::G);
                used = 2;
            }
            // The end of -ing words: DPD "parquin", "campin", "márquetin" for
            // parking, camping, marketing.
            'g' if ends_in_ng(&w) && i + 1 + usize::from(w[n - 1] == 's') == n => {}
            'g' => sounds[0] = Some(if is_front(next) { Sound::X } else { Sound::G }),
            'h' if (i == 0 || starts_with(&w, "dirham") || starts_with(&w, "jihad")) && one_of(H_IS_J) => {
                sounds[0] = Some(Sound::X);
            }
            // Silent (DPD "h" 2).
            'h' => {}
            // jazz [yás], jet [yét] (DPD "j" 3).
            'j' if starts_with(&w, "jazz") || w == ['j', 'e', 't'] || w == ['j', 'e', 't', 's'] => {
                sounds[0] = Some(Sound::Ye);
            }
            'j' => sounds[0] = Some(Sound::X),
            'k' => sounds[0] = Some(Sound::K),
            // ll (DPD "ll" 2 and 6); at the end of a word or before a
            // consonant an l.
            'l' if next == Some('l') => {
                sounds[0] = Some(if is_vowel_at(i + 2) { Sound::Ye } else { Sound::L });
                used = 2;
            }
            'l' => sounds[0] = Some(Sound::L),
            // mn- (DPD "m" 3): mnemotecnia.
            'm' if i == 0 && next == Some('n') => {}
            'm' => sounds[0] = Some(Sound::M),
            'n' => sounds[0] = Some(Sound::N),
            'ñ' => sounds[0] = Some(Sound::Ny),
            // ps-, pt-, pn- (DPD "p" 3 to 5): psicología [sikolojía].
            'p' if i == 0 && matches!(next, Some('s' | 't' | 'n')) && n > 2 => {}
            'p' if next == Some('h') => {
                sounds[0] = Some(Sound::F);
                used = 2;
            }
            'p' => sounds[0] = Some(Sound::P),
            // qu (DPD "q" 2); statu quo keeps its u.
            'q' if next == Some('u') && is_front(at(i + 2)) && !acute_at(i + 1) => {
                sounds[0] = Some(Sound::K);
                used = 2;
            }
            'q' => sounds[0] = Some(Sound::K),
            'r' if next == Some('r') => {
                sounds[0] = Some(Sound::Trill);
                used = 2;
            }
            // DPD "r" 2: the trill at the head of a word and after a
            // consonant of the syllable before it (n, l, s, z), the tap
            // elsewhere.
            'r' => {
                let prefixed = R_AFTER_PREFIX.iter().any(|&(part, place)| place == i && starts_with(&w, part));
                boundary |= prefixed;
                let trill = i == 0 || prefixed || matches!(w[i - 1], 'n' | 'l' | 's' | 'z' | 'ñ');
                sounds[0] = Some(if trill { Sound::Trill } else { Sound::Tap });
            }
            // sh of other languages, for which the profile has no sound of
            // its own: ch, as champú (provisional). Not the silent h of a
            // prefix: deshacer, trashumante.
            's' if next == Some('h') && !starts_with(&w, "desh") && !starts_with(&w, "trashum") => {
                sounds[0] = Some(Sound::Ch);
                used = 2;
            }
            's' => {
                // An s before a consonant at the head of a word takes an e,
                // as the adapted words do: eslogan, esnob, estándar.
                if i == 0 && n > 2 && matches!(next, Some('p' | 't' | 'k' | 'c' | 'l' | 'm' | 'n' | 'f' | 'q')) {
                    out.push(Segment { sound: Sound::E, letter, acute: false, final_y: false, boundary: false });
                }
                sounds[0] = Some(Sound::S);
            }
            // DPD "t" 3: istmo [ísmo], postdata.
            't' if i > 0
                && w[i - 1] == 's'
                && next.is_some_and(|next| {
                    !is_vowel_letter(next) && !matches!(next, 'r' | 'h' | 'l' | 's' | 'y' | 't')
                }) => {}
            't' => sounds[0] = Some(Sound::T),
            // DPD "w": [b] in some names and beside an u or oo (Kuwait,
            // Hollywood), the glide before a vowel, the vowel u elsewhere.
            'w' => {
                let beside_u =
                    i > 0 && w[i - 1] == 'u' || next == Some('u') || next == Some('o') && at(i + 2) == Some('o');
                let before_vowel = is_vowel_at(i + 1) || next == Some('h') && is_vowel_at(i + 2) || next == Some('y');
                sounds[0] = Some(if one_of(W_IS_B) || beside_u {
                    Sound::B
                } else if before_vowel {
                    Sound::W
                } else {
                    Sound::U
                });
            }
            'x' if one_of(X_IS_J) => sounds[0] = Some(Sound::X),
            'x' if i == 0 || one_of(X_IS_S) || X_AFTER_PREFIX.iter().any(|part| starts_with(&w[i..], part)) => {
                sounds[0] = Some(Sound::S);
            }
            'x' => sounds = [Some(Sound::K), Some(Sound::S)],
            // pizza [pítsa].
            'z' if next == Some('z') && i > 0 => {
                sounds = if i + 2 == n { [Some(Sound::S), None] } else { [Some(Sound::T), Some(Sound::S)] };
                used = 2;
            }
            'z' => sounds[0] = Some(Sound::S),
            _ => {}
        }
        // A consonant written twice is one sound, except n (innovar) and the
        // pairs with a rule above.
        if used == 1 && next == Some(c) && matches!(c, 'b' | 'd' | 'f' | 'g' | 'k' | 'm' | 'p' | 's' | 't') {
            used = 2;
        }
        for sound in sounds.into_iter().flatten() {
            // One s where the spelling has two: escena, excelente.
            if sound == Sound::S && out.last().is_some_and(|last| last.sound == Sound::S) {
                continue;
            }
            out.push(Segment { sound, letter, acute: acute_at(letter) && sound.is_vowel(), final_y, boundary });
            boundary = false;
        }
        i += used;
    }
    out
}
