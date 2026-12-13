//! The pronunciation lexicon: `tables/lexicon.txt`, written by
//! `tools/english/lexicon.py` from CMUdict (BSD), Britfone (MIT) and VarCon.
//!
//! One line a word, sorted, in blocks of sixteen: the first word of a block
//! whole after `!`, each other as the number of letters it shares with the
//! word before (one character from `0` up) and the rest. After the tab come
//! three letters, the standing of the entry in American, British and
//! Australian English (`Tier`), and the forms, joined by `|`. A form may
//! begin with tags and a colon: capital letters for the accents it is for
//! (`U`, `G`, `A`), small ones for its use (`n` noun, `v` verb, `j`
//! adjective, `p` past form, `m` another meaning); the first form that fits
//! is the reading where nothing tells the use. The forms are in the notation
//! of `dia.rs`.

use super::accent::Accent;
use std::sync::OnceLock;

static TABLE: &str = include_str!("tables/lexicon.txt");

/// How far a pronunciation is known.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Tier {
    /// Two independent sources agree.
    Verified,
    /// One source has it, and the correspondences of the accents confirm it
    /// against a source of another accent.
    Confirmed,
    /// One source alone.
    Single,
    /// Derived from another accent's form by rule; no source of this accent.
    Derived,
}

impl Tier {
    fn of(letter: u8) -> Tier {
        match letter {
            b'V' => Tier::Verified,
            b'C' => Tier::Confirmed,
            b'S' => Tier::Single,
            _ => Tier::Derived,
        }
    }
}

/// What a word is used as, where its pronunciation depends on it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Use {
    Noun,
    Verb,
    Adjective,
    /// A past form (read, lived).
    Past,
    /// Another meaning with a sound of its own (lead the metal, bass the
    /// fish), which only a cue of the words around it selects.
    Other,
}

impl Use {
    fn tag(self) -> u8 {
        match self {
            Use::Noun => b'n',
            Use::Verb => b'v',
            Use::Adjective => b'j',
            Use::Past => b'p',
            Use::Other => b'm',
        }
    }
}

/// An entry of the lexicon.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Entry {
    tiers: [u8; 3],
    forms: &'static str,
}

impl Entry {
    /// The entry as the table writes it: the three standings and the forms.
    pub(super) fn text(&self) -> String {
        format!("{}{}", String::from_utf8_lossy(&self.tiers), self.forms)
    }

    pub(super) fn tier(&self, accent: Accent) -> Tier {
        Tier::of(self.tiers[accent.index()])
    }

    /// The forms an accent has, each with its tags of use (empty for none).
    pub(super) fn forms(&self, accent: Accent) -> impl Iterator<Item = (&'static str, &'static str)> {
        self.forms.split('|').filter_map(move |form| {
            let (tags, dia) = form.split_once(':').unwrap_or(("", form));
            let accents = tags.bytes().filter(u8::is_ascii_uppercase).count();
            (accents == 0 || tags.as_bytes().contains(&accent.tag()))
                .then(|| (dia, tags.trim_start_matches(|c: char| c.is_ascii_uppercase())))
        })
    }

    /// The form for an accent and a use: the one tagged with the use, else
    /// the first.
    pub(super) fn form(&self, accent: Accent, wanted: Option<Use>) -> Option<&'static str> {
        let tagged = wanted
            .and_then(|wanted| self.forms(accent).find(|(_, uses)| uses.as_bytes().contains(&wanted.tag())))
            .map(|(dia, _)| dia);
        tagged.or_else(|| self.forms(accent).next().map(|(dia, _)| dia))
    }

    /// Whether the entry has a form for the use.
    pub(super) fn has_use(&self, accent: Accent, wanted: Use) -> bool {
        self.forms(accent).any(|(_, uses)| uses.as_bytes().contains(&wanted.tag()))
    }

    /// Whether the forms differ by use (record, lead, read).
    pub(super) fn is_heteronym(&self, accent: Accent) -> bool {
        self.forms(accent).any(|(_, uses)| !uses.is_empty())
    }
}

/// Where each block of the table begins, with its first word.
fn blocks() -> &'static [(&'static str, usize)] {
    static BLOCKS: OnceLock<Vec<(&'static str, usize)>> = OnceLock::new();
    BLOCKS.get_or_init(|| {
        let mut blocks = Vec::with_capacity(TABLE.len() / 250);
        let mut offset = 0;
        for line in TABLE.split_inclusive('\n') {
            if let Some(rest) = line.strip_prefix('!') {
                blocks.push((rest.split('\t').next().unwrap_or_default(), offset));
            }
            offset += line.len();
        }
        blocks
    })
}

/// How many words the table has.
pub(super) fn len() -> usize {
    TABLE.lines().count()
}

/// Curated corrections for lexicon entries where the source dictionaries carry
/// a mis-stressing, a rare/regional variant as primary, or a broken form across
/// accents (each verified against standard dictionaries / Wiktionary).
/// Checked before the front-coded table; both `lookup()` and `entries()` apply
/// these so validation tests check every override.
const OVERRIDES: &[(&str, [u8; 3], &str)] = &[
    // US CMUdict had 'afr@kA (ending in PALM instead of schwa)
    ("africa", *b"VVS", "'afrIk@"),
    // Common un-apostrophized contraction; GB/AU otherwise fell back to G2P "donnt"
    ("dont", *b"VVV", "d'ont"),
    // CMUdict had fy'ansy; standard English is /fiˈɒnseɪ/ ~ /fiˈɑːnseɪ/
    ("fiancee", *b"VVS", "fy'Qns%e"),
    // Days of the week: full -day /ˌdeɪ/ across all accents instead of -dy /di/
    ("friday", *b"VVV", "fr'Yd%e"),
    ("fridays", *b"VVV", "fr'Yd%ez"),
    ("hifi", *b"VVV", "h'Yf%Y"),
    // Britfone had primary stress on first syllable (l'ok%etId)
    ("located", *b"VVS", "l%ok'etId"),
    // Britfone had l'os; standard UK/AU (Los Angeles) is /lɒs/ ~ /lɔs/
    ("los", *b"VVS", "U:l'Os|GA:l'Qs"),
    // "Ms." expands to "Miz" in text.rs; without an entry G2P says /maɪz/
    ("miz", *b"VVV", "m'Iz"),
    ("monday", *b"VVV", "m'Vnd%e"),
    ("mondays", *b"VVV", "m'Vnd%ez"),
    // Britfone had pl'ed ("played"); standard UK/AU/US is TRAP /plæd/ ~ /plad/
    ("plaid", *b"VVS", "pl'ad"),
    // Common developer database name
    ("postgres", *b"VVV", "p'ostgr%Es"),
    // CMUdict had pr'QdVkts with full STRUT in the weak syllable
    ("products", *b"VVS", "pr'Qd@kts"),
    // Wiktionary AU entry gave r'Il ("rill"); General Australian is NEAR /ɹɪəl/
    ("real", *b"VVS", "U:r'il|GA:r'7l"),
    ("saturday", *b"VVV", "s'at@rd%e"),
    ("saturdays", *b"VVV", "s'at@rd%ez"),
    ("scifi", *b"VVV", "s'Yf%Y"),
    ("sunday", *b"VVV", "s'Vnd%e"),
    ("sundays", *b"VVV", "s'Vnd%ez"),
    ("thursday", *b"VVV", "T'3rzd%e"),
    ("thursdays", *b"VVV", "T'3rzd%ez"),
    // CMUdict had t'uS ("toosh"); touché is /tuːˈʃeɪ/
    ("touche", *b"VVS", "tuS'e"),
    // Britfone had single-syllable tr'YN; two syllables /ˈtɹaɪ.ɪŋ/ is clearer
    ("trying", *b"VVS", "tr'YIN"),
    ("tuesday", *b"VVV", "U:t'uzd%e|GA:tj'uzd%e"),
    ("tuesdays", *b"VVV", "U:t'uzd%ez|GA:tj'uzd%ez"),
    // CMUdict had w'EbpIJ ("web-pidj"); compound web+page has FACE in second part
    ("webpage", *b"VVS", "w'Ebp%eJ"),
    ("wednesday", *b"VVV", "w'Enzd%e"),
    ("wednesdays", *b"VVV", "w'Enzd%ez"),
    // Derived from US w'Vts into GB/AU; British/Australian what's has LOT /wɒts/ ~ /wɔts/
    ("what's", *b"VVS", "U:w'Vts|GA:w'Qts"),
    // CMUdict had w'@ts; used in WhatsApp and informal contractions
    ("whats", *b"VVS", "U:w'Vts|GA:w'Qts"),
    // Standard brand pronunciation across accents
    ("whatsapp", *b"VVS", "U:w%Vts'ap|GA:w%Qts'ap"),
    // Lowercase/titlecase "wi" only arises from split "Wi-Fi" (e.g. VoiceOver
    // stripping hyphens or speaking "Wi hyphen Fi"); all-caps "WI" stays letters.
    ("wi", *b"VVV", "w'Y"),
    ("yesterday", *b"VVV", "j'Est@rd%e"),
    ("yesterdays", *b"VVV", "j'Est@rd%ez"),
];

fn override_entry(word: &str) -> Option<Entry> {
    OVERRIDES
        .binary_search_by_key(&word, |&(key, _, _)| key)
        .ok()
        .map(|i| Entry { tiers: OVERRIDES[i].1, forms: OVERRIDES[i].2 })
}

/// The entry of a word, written in small letters.
pub(super) fn lookup(word: &str) -> Option<Entry> {
    if let Some(entry) = override_entry(word) {
        return Some(entry);
    }
    let blocks = blocks();
    let block = blocks.partition_point(|&(first, _)| first <= word).checked_sub(1)?;
    let end = blocks.get(block + 1).map_or(TABLE.len(), |&(_, offset)| offset);
    let mut previous = String::new();
    for line in TABLE[blocks[block].1..end].lines() {
        let (head, value) = line.split_once('\t')?;
        let shared = match head.as_bytes().first()? {
            b'!' => 0,
            &count => usize::from(count - b'0'),
        };
        previous.truncate(shared);
        previous.push_str(&head[1..]);
        match previous.as_str().cmp(word) {
            std::cmp::Ordering::Less => {}
            std::cmp::Ordering::Equal => {
                let tiers = value.as_bytes().get(..3)?;
                return Some(Entry { tiers: [tiers[0], tiers[1], tiers[2]], forms: &value[3..] });
            }
            std::cmp::Ordering::Greater => return None,
        }
    }
    None
}

/// Every word of the table with its entry, in order.
#[cfg(test)]
pub(super) fn entries() -> impl Iterator<Item = (String, Entry)> {
    let mut previous = String::new();
    TABLE.lines().filter_map(move |line| {
        let (head, value) = line.split_once('\t')?;
        let shared = match head.as_bytes().first()? {
            b'!' => 0,
            &count => usize::from(count - b'0'),
        };
        previous.truncate(shared);
        previous.push_str(&head[1..]);
        let tiers = value.as_bytes().get(..3)?;
        let entry =
            override_entry(&previous).unwrap_or(Entry { tiers: [tiers[0], tiers[1], tiers[2]], forms: &value[3..] });
        Some((previous.clone(), entry))
    })
}
