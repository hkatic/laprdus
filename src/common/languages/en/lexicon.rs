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

/// The entry of a word, written in small letters.
pub(super) fn lookup(word: &str) -> Option<Entry> {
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
        Some((previous.clone(), Entry { tiers: [tiers[0], tiers[1], tiers[2]], forms: &value[3..] }))
    })
}
