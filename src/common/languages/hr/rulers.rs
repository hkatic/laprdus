//! Rulers and popes, whose number is an ordinal: Karlo V., Ivana Pavla II., Elizabeti II.
//! (ISSUES.md I-157, I-220). Only these names: Parlament 5. primjećuje is the number of a
//! paragraph.
//!
//! The same text in `hr`, `sr` and `bs`.

use crate::text::numbers::roman::declined;

/// The masculine names, each with the stem of its other cases.
#[rustfmt::skip]
const KINGS: &[(&str, &str)] = &[
    ("aleksandar", "aleksandr"), ("petar", "petr"), ("dmitar", "dmitr"), ("pavao", "pavl"), ("pavle", "pavl"),
    ("karlo", "karl"), ("mihajlo", "mihajl"), ("mihailo", "mihail"), ("tvrtko", "tvrtk"), ("siksto", "sikst"),
    ("pio", "pij"), ("umberto", "umbert"), ("danilo", "danil"), ("teodozije", "teodozij"), ("aleksije", "aleksij"),
    ("vasilije", "vasilij"), ("bazilije", "bazilij"), ("bonifacije", "bonifacij"), ("honorije", "honorij"),
    ("julije", "julij"), ("sergije", "sergij"), ("gelazije", "gelazij"), ("đorđe", "đorđ"), ("silvestar", "silvestr"),
    ("darije", "darij"), ("kserkso", "kserks"), ("artakserkso", "artakserks"), ("juraj", "jurj"),
    ("benedikt", "benedikt"), ("boleslav", "boleslav"), ("eduard", "eduard"), ("edvard", "edvard"),
    ("ferdinand", "ferdinand"), ("filip", "filip"), ("fridrik", "fridrik"), ("fridrih", "fridrih"),
    ("friedrich", "friedrich"), ("grgur", "grgur"), ("gustav", "gustav"), ("henrik", "henrik"), ("henri", "henri"),
    ("inocent", "inocent"), ("ivan", "ivan"), ("jovan", "jovan"), ("jakov", "jakov"), ("josip", "josip"),
    ("josif", "josif"), ("kazimir", "kazimir"), ("klement", "klement"), ("konstantin", "konstantin"),
    ("krešimir", "krešimir"), ("kristijan", "kristijan"), ("ladislav", "ladislav"), ("vladislav", "vladislav"),
    ("lav", "lav"), ("leon", "leon"), ("leopold", "leopold"), ("luj", "luj"), ("ludvig", "ludvig"),
    ("ludovik", "ludovik"), ("ljudevit", "ljudevit"), ("mehmed", "mehmed"), ("miroslav", "miroslav"),
    ("murat", "murat"), ("olaf", "olaf"), ("oton", "oton"), ("ramzes", "ramzes"), ("rikard", "rikard"),
    ("ričard", "ričard"), ("richard", "richard"), ("rudolf", "rudolf"), ("selim", "selim"), ("stefan", "stefan"),
    ("stjepan", "stjepan"), ("sulejman", "sulejman"), ("šarl", "šarl"), ("tomislav", "tomislav"), ("urban", "urban"),
    ("uroš", "uroš"), ("vilim", "vilim"), ("vilijam", "vilijam"), ("vilhelm", "vilhelm"), ("wilhelm", "wilhelm"),
    ("vuk", "vuk"), ("džordž", "džordž"), ("džejms", "džejms"), ("viktor", "viktor"), ("emanuel", "emanuel"),
    ("alfonz", "alfonz"), ("alfons", "alfons"), ("simeon", "simeon"), ("milan", "milan"), ("trpimir", "trpimir"),
    ("branimir", "branimir"), ("držislav", "držislav"), ("muncimir", "muncimir"), ("koloman", "koloman"),
    ("emerik", "emerik"), ("žigmund", "žigmund"), ("sigismund", "sigismund"), ("matijaš", "matijaš"),
    ("vjenceslav", "vjenceslav"), ("vaclav", "vaclav"), ("otokar", "otokar"), ("bajazid", "bajazid"),
    ("osman", "osman"), ("ahmed", "ahmed"), ("ibrahim", "ibrahim"), ("hamid", "hamid"), ("ptolemej", "ptolemej"),
    ("antioh", "antioh"), ("amenhotep", "amenhotep"), ("tutmozis", "tutmozis"), ("harald", "harald"),
    ("haakon", "haakon"), ("erik", "erik"), ("valdemar", "valdemar"), ("maksimilijan", "maksimilijan"),
    ("justinijan", "justinijan"), ("justin", "justin"), ("mihael", "mihael"), ("roman", "roman"),
    ("celestin", "celestin"), ("hadrijan", "hadrijan"), ("eugen", "eugen"), ("kalist", "kalist"),
    ("pashal", "pashal"), ("robert", "robert"), ("albert", "albert"), ("manuel", "manuel"),
    ("nabukodonozor", "nabukodonozor"), ("napoleon", "napoleon"), ("amadej", "amadej"), ("čarls", "čarls"),
    ("august", "august"), ("albreht", "albreht"), ("juraj", "juraj"), ("demetrije", "demetrij"),
    ("dimitrije", "dimitrij"), ("obrenović", "obrenović"), ("karađorđević", "karađorđević"), ("boris", "boris"),
    ("bernard", "bernard"), ("aleksej", "aleksej"), ("cosimo", "cosim"), ("herman", "herman"), ("ulrik", "ulrik"),
    ("nikolaj", "nikolaj"), ("george", "georg"), ("đurađ", "đurađ"), ("fjodor", "fjodor"), ("william", "william"),
    ("maximilian", "maximilian"), ("charles", "charles"), ("louis", "louis"),
];

/// The masculine names that decline like the feminine ones.
#[rustfmt::skip]
const KINGS_IN_A: &[(&str, &str)] = &[
    ("franjo", "franj"), ("nikola", "nikol"), ("matija", "matij"), ("andrija", "andrij"), ("bela", "bel"),
    ("gejza", "gejz"), ("mustafa", "mustaf"), ("đuro", "đur"),
];

#[rustfmt::skip]
const QUEENS: &[(&str, &str)] = &[
    ("elizabeta", "elizabet"), ("jelisaveta", "jelisavet"), ("katarina", "katarin"), ("kristina", "kristin"),
    ("margareta", "margaret"), ("marija", "marij"), ("izabela", "izabel"), ("kleopatra", "kleopatr"), ("ana", "an"),
    ("julijana", "julijan"), ("vilhelmina", "vilhelmin"),
];

#[rustfmt::skip]
const TITLES: &[(&str, &str)] = &[
    ("kralj", "kralj"), ("car", "car"), ("knez", "knez"), ("ban", "ban"), ("sultan", "sultan"),
    ("faraon", "faraon"), ("šah", "šah"), ("kan", "kan"), ("princ", "princ"), ("grof", "grof"),
    ("patrijarh", "patrijarh"), ("despot", "despot"), ("imperator", "imperator"), ("herceg", "herceg"),
    ("veliknez", "veliknez"),
];

const TITLES_IN_A: &[(&str, &str)] = &[("papa", "pap"), ("vojvoda", "vojvod"), ("nadvojvoda", "nadvojvod")];

const TITLES_OF_QUEENS: &[(&str, &str)] =
    &[("kraljica", "kraljic"), ("carica", "caric"), ("kneginja", "kneginj"), ("princeza", "princez")];

/// Names of anybody, who has a day and not a number (Marija 12. ima ispit), and whose I. or
/// V. is the letter of a surname (Ivan V. je uhićen).
#[rustfmt::skip]
pub const EVERYDAY: &[&str] = &[
    "aleksandar", "andrija", "filip", "ivan", "izabela", "jakov", "josip", "jovan", "juraj", "karlo", "katarina",
    "kristijan", "kristina", "margareta", "marija", "matija", "miroslav", "nikola", "pavao", "pavle", "petar",
    "stefan", "stjepan", "tomislav", "uroš", "vuk", "ana", "milan", "robert", "viktor", "mihael", "roman", "albert",
    "mihajlo", "mihailo", "danilo", "branimir", "krešimir", "leon", "erik", "emanuel", "đorđe", "eugen", "franjo",
    "elizabeta", "julijana", "osman", "ahmed", "ibrahim", "mustafa", "justin", "vladislav", "ladislav", "boris",
    "bernard", "aleksej", "herman", "đuro", "fjodor",
];

/// The names of dynasties and what else stands behind a ruler's number and nobody's initial.
#[rustfmt::skip]
pub const DYNASTIES: &[&str] = &[
    "habsbur", "karađorđević", "obrenović", "nemanjić", "kotromanić", "njegoš", "anžuvin", "jagelović", "komnen",
    "paleolog", "romanov", "barbaros", "burbon", "bourbon", "stuart", "tudor", "arpadović", "trpimirović",
];

/// Whether a sentence speaks of rulers by a word: vladao, prijestolje, kraljevi. A word with
/// a `capital` may be a place or a surname, and is none here: Kraljevica, Kraljević, Plemić.
/// The titles are asked for apart. Nothing that is said of anybody belongs here: a house is
/// inherited too, and a policeman besieges one (ISSUES.md I-226).
pub fn is_royal(word: &str, capital: bool) -> bool {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "kraljevin", "kraljevsk", "kraljevstv", "krunjen", "krunis", "okrunjen", "okrunis", "vladao", "vladar",
        "vladavin", "vladal", "prijestol", "prestol", "dinasti", "carstv", "papinsk", "plemstv", "monarh", "habsbur",
        "osmansk", "feudal",
    ];
    // (not kralježnica, nor bitkoin)
    const SMALL_STEMS: &[&str] = &["kraljev", "kraljic", "plemić"];
    const FORMS: &[&str] = &["presto", "bitka", "bitke", "bitci", "bitki", "bitku", "bitkom", "bitkama"];
    FORMS.contains(&word)
        || STEMS.iter().any(|stem| word.starts_with(stem))
        || !capital && SMALL_STEMS.iter().any(|stem| word.starts_with(stem))
}

const MASCULINE: &[(&str, &str)] = &[("a", "og"), ("u", "om"), ("om", "im"), ("em", "im")];
const MASCULINE_IN_A: &[(&str, &str)] = &[("e", "og"), ("i", "om"), ("u", "og"), ("om", "im")];
const FEMININE: &[(&str, &str)] = &[("e", "e"), ("i", "oj"), ("u", "u"), ("om", "Om")];

/// The nominative of a ruler's name in small Latin letters and the ending of the ordinal
/// behind it.
pub fn ruler(name: &str, _governor: &str) -> Option<(&'static str, &'static str)> {
    declined(name, KINGS, "i", MASCULINE)
        .or_else(|| declined(name, KINGS_IN_A, "i", MASCULINE_IN_A))
        .or_else(|| declined(name, QUEENS, "a", FEMININE))
}

/// The ending of the ordinal behind the name that a title stands before: kralja, papi.
pub fn title(word: &str, _governor: &str) -> Option<&'static str> {
    declined(word, TITLES, "i", MASCULINE)
        .or_else(|| declined(word, TITLES_IN_A, "i", MASCULINE_IN_A))
        .or_else(|| declined(word, TITLES_OF_QUEENS, "a", FEMININE))
        .map(|(_, ending)| ending)
}

/// What a ruler is called behind the number: Karlo V. Habsburški, Hermana II. Celjskog; an
/// adjective with the ending that the ordinal has too, a second name (Maksimilijan II. Emanuel)
/// or an epithet without one.
pub fn byname(word: &str) -> Option<&'static str> {
    #[rustfmt::skip]
    const NAMES: &[&str] = &[
        "karađorđević", "obrenović", "petrović", "njegoš", "nemanjić", "kotromanić", "arpadović", "anžuvin",
        "jagelović", "komnen", "paleolog", "barbaros", "romanov", "habsburgov", "trpimirović", "šubić", "balšić",
        "branković", "bourbon", "burbon", "sforza", "aleksejevič", "emanuel", "adolf", "august", "albert", "viljem",
        "mudr", "lijep", "lep", "smjel", "smel", "pobožn", "hrabr", "osvajač", "mlađ", "starij", "debel", "katolič",
        "bonapart", "oslobodi", "ujedinitelj", "pravedn", "lavlj", "tvrtković", "tomašević",
    ];
    const ENDINGS: [(&str, &str); 9] = [
        ("i", "i"),
        ("og", "og"),
        ("oga", "og"),
        ("om", "om"),
        ("im", "im"),
        ("a", "a"),
        ("e", "e"),
        ("oj", "oj"),
        ("u", "u"),
    ];
    let adjective = ["sk", "šk", "čk", "velik"].iter().find_map(|stem| {
        let at = word.rfind(stem)?;
        let ending = &word[at + stem.len()..];
        ENDINGS.iter().find(|(tail, _)| at + stem.len() > 3 && *tail == ending).map(|&(_, ordinal)| ordinal)
    });
    // Ivan IV. Grozni, Sulejmana I. Veličanstvenog (ISSUES.md I-254)
    let epithet = ["grozn", "veličanstven", "siln", "star"].iter().find_map(|stem| {
        let ending = word.strip_prefix(stem)?;
        ENDINGS.iter().find(|(tail, _)| *tail == ending).map(|&(_, ordinal)| ordinal)
    });
    adjective.or(epithet).or_else(|| NAMES.iter().any(|stem| word.starts_with(stem)).then_some(""))
}
