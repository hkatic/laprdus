//! Where the stress of a Polish word falls when the lexicon has no entry for
//! it.
//!
//! The stress is on the second syllable from the end (Dunaj 2006, § 19; the
//! lesson "Zasady akcentowania wyrazów w języku polskim" of the Zintegrowana
//! Platforma Edukacyjna, "ZPE"). Its classes of exceptions that a rule can
//! find (the words one by one are entries of `lexicon::HAND_ENTRIES`):
//!
//! - the loans in -ika/-yka and the nouns of persons in -ik/-yk of the
//!   sciences and arts, on the third syllable from the end in every form as
//!   long as the nominative (matematyka, matematyki, muzyką) or, of a person,
//!   as the genitive (matematyka, matematyków, katolików), on the second in
//!   the others (matematykami, matematykowi) (Dunaj § 19.1, 19.2; ZPE; the
//!   advice of the University of Gdańsk on pirotechnika, katolików,
//!   makrobiotyka, agrotechnika, stylistyka; not narkotyki, kanonika,
//!   Fryderyka). The stems of `IKA_STEMS`; the dictionaries' list follows
//!   with the generated tables;
//! - a past form with -śmy, -ście and a conditional form with -by, -bym,
//!   -byś, -byśmy, -byście: the host before the mobile ending is stressed as
//!   a word of its own (pisaliśmy, czytałbym, napisalibyśmy: Dunaj § 19.3,
//!   19.4; ZPE), and so are the conjunctions with those endings (abyście,
//!   żebyśmy, jeśliby, ponieważby: ZPE). Not the nouns, adjectives and adverbs
//!   that only end so (żałoby, specjaliście: `MOBILE_GUARD`);
//! - the numerals in -kroć, on the third syllable from the end (częstokroć,
//!   kilkakroć: Dunaj § 19.5; tysiąckroć: ZPE).

use super::phonemize::syllable_count;
use crate::text::frontend::letters::is_one_of;
use crate::text::table;

/// The words that end as a past or conditional form does and are none
/// (generated from SGJP by `tools/formant/polish_words.py stress`).
static MOBILE_GUARD: &str = include_str!("tables/mobile_guard.txt");

/// The stems of the loans in -ika/-yka and of the nouns of persons in -ik/-yk
/// before their k, as Dunaj (§ 19.1, 19.2: botanika, dynamika, gramatyka,
/// informatyka, logika, matematyka, muzyka, matematyk), the ZPE lesson
/// (polityka, fizyka, polityk, fizyk) and the University of Gdańsk
/// (pirotechnika, makrobiotyka, agrotechnika, stylistyka, katolik) give them.
const IKA_STEMS: &[&str] = &[
    "agrotechni",
    "botani",
    "dynami",
    "fizy",
    "gramaty",
    "informaty",
    "katoli",
    "logi",
    "makrobioty",
    "matematy",
    "muzy",
    "pirotechni",
    "polity",
    "stylisty",
];

/// The endings after the stem of `IKA_STEMS`: the cases of the noun in -ka
/// and of the person in -k.
const IKA_ENDINGS: &[&str] =
    &["ka", "ki", "ce", "kę", "ką", "ko", "k", "ku", "kiem", "kowi", "cy", "ków", "kom", "kami", "kach"];

/// The conjunctions a mobile ending joins (ZPE: abyście, żebyśmy, jeśliby,
/// ponieważby), stressed as words of their own.
const CONJUNCTIONS: &[&str] =
    &["aby", "żeby", "gdyby", "jakby", "jeśli", "jeżeli", "ponieważ", "chociaż", "choć", "gdy", "że", "bo"];

/// The mobile endings, the longest first.
const CONDITIONAL_ENDINGS: &[&str] = &["byśmy", "byście", "bym", "byś", "by"];
const PAST_ENDINGS: &[&str] = &["śmy", "ście"];

/// The stressed syllable of a word of `syllables` syllables (an index into
/// its syllables from the first); `None` for one without a syllable.
pub fn place(word: &[char], syllables: usize) -> Option<usize> {
    if syllables == 0 {
        return None;
    }
    let penultimate = syllables.saturating_sub(2);
    if let Some(at) = ika(word, syllables) {
        return Some(at);
    }
    if let Some(host) = mobile_host(word) {
        let of_host = syllable_count(host);
        if of_host >= 1 && of_host < syllables {
            return Some(of_host.saturating_sub(2));
        }
    }
    if syllables >= 3 && word.ends_with(&['k', 'r', 'o', 'ć']) {
        return Some(syllables - 3);
    }
    Some(penultimate)
}

/// The third syllable from the end of a form of `IKA_STEMS` as long as the
/// nominative of the noun in -ka.
fn ika(word: &[char], syllables: usize) -> Option<usize> {
    IKA_STEMS.iter().find_map(|stem| {
        let stem: Vec<char> = stem.chars().collect();
        let rest = word.strip_prefix(stem.as_slice())?;
        let base = syllable_count(&stem);
        (is_one_of(rest, IKA_ENDINGS) && syllables == base + 1 && base >= 2).then(|| base - 2)
    })
}

/// The host of a mobile ending: the past or conditional form or the
/// conjunction before it.
fn mobile_host(word: &[char]) -> Option<&[char]> {
    let text: String = word.iter().collect();
    if table::contains(MOBILE_GUARD, &text) {
        return None;
    }
    let ends = |host: &[char], endings: &[&str]| endings.iter().any(|ending| host.ends_with(&chars(ending)));
    for ending in CONDITIONAL_ENDINGS {
        if let Some(host) = word.strip_suffix(chars(ending).as_slice())
            && (ends(host, &["ł", "ła", "ło", "li", "ły"]) || is_one_of(host, CONJUNCTIONS))
        {
            return Some(host);
        }
    }
    for ending in PAST_ENDINGS {
        if let Some(host) = word.strip_suffix(chars(ending).as_slice())
            && (ends(host, &["li", "ły"]) || is_one_of(host, CONJUNCTIONS))
        {
            return Some(host);
        }
    }
    None
}

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}
