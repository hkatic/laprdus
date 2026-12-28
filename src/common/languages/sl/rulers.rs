//! Rulers and popes, whose number is an ordinal: Janez Pavel II. is Janez Pavel drugi, with
//! Janezom Pavlom drugim, Elizabete druge (ISSUES.md I-220). The ordinal declines as any
//! adjective (Slovenski pravopis 2001, drúgi -a -o).

use crate::text::numbers::roman::declined;

/// The masculine names, each with the stem of its other cases.
#[rustfmt::skip]
const KINGS: &[(&str, &str)] = &[
    ("pavel", "pavl"), ("peter", "petr"), ("aleksander", "aleksandr"), ("karel", "karl"), ("sikst", "sikst"),
    ("pij", "pij"), ("teodozij", "teodozij"), ("aleksij", "aleksij"), ("bonifacij", "bonifacij"),
    ("honorij", "honorij"), ("julij", "julij"), ("darej", "darej"), ("artakserks", "artakserks"),
    ("kserks", "kserks"), ("jurij", "jurij"), ("janez", "janez"), ("benedikt", "benedikt"), ("nikolaj", "nikolaj"),
    ("ludvik", "ludvik"), ("friderik", "friderik"), ("henrik", "henrik"), ("klemen", "klemen"),
    ("konstantin", "konstantin"), ("urban", "urban"), ("gregor", "gregor"), ("rudolf", "rudolf"),
    ("ferdinand", "ferdinand"), ("franc", "franc"), ("jožef", "jožef"), ("leopold", "leopold"),
    ("maksimilijan", "maksimilijan"), ("oton", "oton"), ("otokar", "otokar"), ("viljem", "viljem"),
    ("filip", "filip"), ("ivan", "ivan"), ("kazimir", "kazimir"), ("simeon", "simeon"), ("štefan", "štefan"),
    ("inocenc", "inocenc"), ("leon", "leon"), ("mihael", "mihael"), ("andrej", "andrej"), ("celestin", "celestin"),
    ("evgen", "evgen"), ("manuel", "manuel"), ("murat", "murat"), ("mehmed", "mehmed"), ("mohamed", "mohamed"),
    ("selim", "selim"), ("sulejman", "sulejman"), ("bajazid", "bajazid"), ("ramzes", "ramzes"),
    ("ptolemaj", "ptolemaj"), ("antioh", "antioh"), ("alfonz", "alfonz"), ("jakob", "jakob"), ("edvard", "edvard"),
    ("rihard", "rihard"), ("viktor", "viktor"), ("emanuel", "emanuel"), ("gustav", "gustav"),
    ("kristijan", "kristijan"), ("harald", "harald"), ("olaf", "olaf"), ("erik", "erik"), ("boleslav", "boleslav"),
    ("vladislav", "vladislav"), ("ladislav", "ladislav"), ("žigmund", "žigmund"), ("konrad", "konrad"),
    ("robert", "robert"), ("albert", "albert"), ("justinijan", "justinijan"), ("hadrijan", "hadrijan"),
    ("omar", "omar"), ("abdulah", "abdulah"), ("husein", "husein"), ("klement", "klement"), ("silvester", "silvestr"),
    ("humbert", "humbert"), ("umberto", "umbert"), ("nabukadnezar", "nabukadnezar"), ("napoleon", "napoleon"),
    ("albreht", "albreht"), ("gebhard", "gebhard"), ("karl", "karl"), ("amadej", "amadej"), ("bazilij", "bazilij"),
    ("boris", "boris"), ("bernard", "bernard"), ("aleksej", "aleksej"), ("cosimo", "cosim"), ("herman", "herman"),
    ("ulrik", "ulrik"), ("george", "georg"), ("louis", "louis"), ("adolf", "adolf"), ("amenhotep", "amenhotep"),
    ("tutmozis", "tutmozis"),
];

/// The masculine names that decline like the feminine ones.
const KINGS_IN_A: &[(&str, &str)] = &[("matija", "matij"), ("bela", "bel")];

#[rustfmt::skip]
const QUEENS: &[(&str, &str)] = &[
    ("elizabeta", "elizabet"), ("katarina", "katarin"), ("marija", "marij"), ("margareta", "margaret"),
    ("kristina", "kristin"), ("izabela", "izabel"), ("ana", "an"), ("kleopatra", "kleopatr"),
    ("viljemina", "viljemin"), ("julijana", "julijan"),
];

#[rustfmt::skip]
const TITLES: &[(&str, &str)] = &[
    ("papež", "papež"), ("kralj", "kralj"), ("cesar", "cesarj"), ("car", "carj"), ("knez", "knez"),
    ("sultan", "sultan"), ("faraon", "faraon"), ("šah", "šah"), ("princ", "princ"), ("grof", "grof"),
    ("patriarh", "patriarh"),
];

const TITLES_IN_A: &[(&str, &str)] = &[("vojvoda", "vojvod"), ("nadvojvoda", "nadvojvod")];

const TITLES_OF_QUEENS: &[(&str, &str)] =
    &[("kraljica", "kraljic"), ("cesarica", "cesaric"), ("carica", "caric"), ("kneginja", "kneginj")];

/// Names of anybody, whose I. or V. is the letter of a surname.
#[rustfmt::skip]
pub const EVERYDAY: &[&str] = &[
    "aleksander", "peter", "pavel", "karel", "jurij", "janez", "franc", "jožef", "filip", "ivan", "štefan", "leon",
    "mihael", "andrej", "jakob", "viktor", "robert", "albert", "erik", "elizabeta", "katarina", "marija", "margareta",
    "kristina", "ana", "julijana", "matija", "ludvik", "friderik", "henrik", "gregor", "rudolf", "ferdinand", "urban",
    "klemen", "simeon", "omar", "aleksij", "julij", "boris", "bernard", "aleksej", "herman", "adolf",
];

/// What stands behind a ruler's number and nobody's initial.
pub const DYNASTIES: &[&str] = &["habsbur", "karađorđević", "obrenović", "burbon"];

/// Whether a sentence speaks of rulers by a word: vladal, prestol, kraljevi. A word with a
/// `capital` may be a place or a surname, and is none here: Kraljevica, Škofja Loka, Grof. The
/// titles are asked for apart. Not prestolnica, the capital city, nor cesarski rez (ISSUES.md
/// I-226).
pub fn is_royal(word: &str, capital: bool) -> bool {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "kraljestv", "kraljevin", "cesarstv", "kronan", "vladal", "vladar", "vladavin", "dinasti", "papešk", "plemstv",
        "monarh", "habsbur", "osmansk",
    ];
    const SMALL_STEMS: &[&str] = &["kraljev", "kraljic", "cesarjev", "cesaric", "plemič"];
    const SMALL_FORMS: &[&str] = &["škof", "škofa", "škofu", "škofom", "škofje", "škofov"];
    const FORMS: &[&str] = &["prestol", "prestola", "prestolu", "prestolom", "bitka", "bitke", "bitki", "bitko"];
    FORMS.contains(&word)
        || STEMS.iter().any(|stem| word.starts_with(stem))
        || !capital && (SMALL_FORMS.contains(&word) || SMALL_STEMS.iter().any(|stem| word.starts_with(stem)))
}

const FEMININE: &[(&str, &str)] = &[("e", "e"), ("i", "i"), ("o", "O")];

fn masculine(governor: &str) -> [(&'static str, &'static str); 4] {
    let locative = ["v", "na", "o", "ob", "pri", "po"].contains(&governor);
    [("a", "ega"), ("u", if locative { "em" } else { "emu" }), ("om", "im"), ("em", "im")]
}

fn masculine_in_a(governor: &str) -> [(&'static str, &'static str); 3] {
    let with = ["s", "z", "pred", "med", "nad", "pod", "za"].contains(&governor);
    let locative = ["v", "na", "o", "ob", "pri", "po"].contains(&governor);
    [("e", "ega"), ("i", if locative { "em" } else { "emu" }), ("o", if with { "im" } else { "ega" })]
}

/// The nominative of a ruler's name in small letters and the ending of the ordinal behind it,
/// by the word before the phrase: o Janezu Pavlu drugem, Janezu Pavlu drugemu.
pub fn ruler(name: &str, governor: &str) -> Option<(&'static str, &'static str)> {
    declined(name, KINGS, "i", &masculine(governor))
        .or_else(|| declined(name, KINGS_IN_A, "i", &masculine_in_a(governor)))
        .or_else(|| declined(name, QUEENS, "a", FEMININE))
}

/// The ending of the ordinal behind the name that a title stands before: kralja, papežu.
pub fn title(word: &str, governor: &str) -> Option<&'static str> {
    declined(word, TITLES, "i", &masculine(governor))
        .or_else(|| declined(word, TITLES_IN_A, "i", &masculine_in_a(governor)))
        .or_else(|| declined(word, TITLES_OF_QUEENS, "a", FEMININE))
        .map(|(_, ending)| ending)
}

/// What a ruler is called behind the number: Karel V. Habsburški, Hermana II. Celjskega; an
/// adjective with the ending that the ordinal has too.
pub fn byname(word: &str) -> Option<&'static str> {
    const ENDINGS: [(&str, &str); 8] =
        [("i", "i"), ("ega", "ega"), ("emu", "emu"), ("em", "em"), ("im", "im"), ("a", "a"), ("e", "e"), ("o", "O")];
    let adjective = ["sk", "šk", "velik"].iter().find_map(|stem| {
        let at = word.rfind(stem)?;
        let ending = &word[at + stem.len()..];
        ENDINGS.iter().find(|(tail, _)| at + stem.len() > 3 && *tail == ending).map(|&(_, ordinal)| ordinal)
    });
    // Ivan IV. Grozni, Sulejman I. Veličastni (ISSUES.md I-254)
    let epithet = ["grozn", "veličastn"].iter().find_map(|stem| {
        let ending = word.strip_prefix(stem)?;
        ENDINGS.iter().find(|(tail, _)| *tail == ending).map(|&(_, ordinal)| ordinal)
    });
    #[rustfmt::skip]
    const NAMES: &[&str] = &[
        "karađorđević", "adolf", "emanuel", "avgust", "albert", "sforza", "alcibiad", "modr", "lep", "pogumn", "drzn",
        "pobožn", "osvajal", "starejš", "mlajš", "bonapart",
    ];
    adjective.or(epithet).or_else(|| NAMES.iter().any(|stem| word.starts_with(stem)).then_some(""))
}
