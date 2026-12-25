//! Serbian numerals in a sentence: the number words, the agreement of one
//! and two with the noun, ordinals in the noun's case, dates, ranges and the
//! nouns of the unit signs (prvo mesto, na prvom mestu, sedmog oktobra,
//! jedna kuća, dve kuće, jedan evro, dva evra, pet stepeni Celzijusa,
//! hiljadu trista sedamnaest).

use crate::text::numbers::cardinal::{Numerals, SOUTH_SLAVIC_SCALES, ScaleAgreement};
use crate::text::numbers::scan::{
    DecimalRange, Link, OrdinalChain, Out, Prev, Text, Unit, UnitAt, is_year, join_parts, last_digit, last_token,
    latin, latin_word, part_break, read_glued_minus, say, small_value, starts_clause, strip_zeros,
};
use crate::text::numbers::{Grammar, NumberReader, PriceRange};

/// The Serbian number words: 1 takes the singular of a scale word (jedan
/// milion, hiljadu), 2 to 4 its special plural (dva miliona, dve hiljade),
/// 5 and above, 0 and 11 to 19 the genitive plural (pet hiljada, pet
/// miliona); one and two agree with the feminine scale words (dve hiljade,
/// dvadeset jedna hiljada, dve milijarde). Serbian has hiljada, milion,
/// dvesta.
static NUMERALS: Numerals = Numerals {
    digits: ["nula", "jedan", "dva", "tri", "četiri", "pet", "šest", "sedam", "osam", "devet"],
    two_alone: "dva",
    teens: [
        "",
        "jedanaest",
        "dvanaest",
        "trinaest",
        "četrnaest",
        "petnaest",
        "šesnaest",
        "sedamnaest",
        "osamnaest",
        "devetnaest",
    ],
    tens: [
        "",
        "deset",
        "dvadeset",
        "trideset",
        "četrdeset",
        "pedeset",
        "šezdeset",
        "sedamdeset",
        "osamdeset",
        "devedeset",
    ],
    hundreds: ["", "sto", "dvesta", "trista", "četiristo", "petsto", "šesto", "sedamsto", "osamsto", "devetsto"],
    // The accusative for 1000 itself, the nominative plural for 2-4, the
    // genitive plural for 0 and 5-9
    thousand: ["hiljadu", "hiljade", "hiljade", "hiljada"],
    million: ["lion", "liona", "liona", "liona"],
    milliard: ["lijarda", "lijarde", "lijarde", "lijardi"],
    scales: SOUTH_SLAVIC_SCALES,
    feminine_thousand: true,
    ones_first: false,
    plural_after_compound_one: false,
    scale_agreement: ScaleAgreement::OneAndTwo { one: "jedna", two: "dve" },
};

/// The nouns of %, €, $ and °.
static UNITS: [Unit; 4] = [
    Unit::counted("%", "posto", "posto", "posto", "posto"),
    Unit::counted("€", "evro", "evra", "evra", "evra"),
    Unit::counted("$", "dolar", "dolara", "dolara", "dolara"),
    Unit::counted("°", "stepen", "stepena", "stepeni", "stepena"),
];

/// The scale of °C, in the genitive.
const CELSIUS: &str = " Celzijusa";

/// Two before a feminine noun.
const TWO_FEMININE: &str = "dve";

/// Four in a compound: četvorosobni.
const FOUR_COMPOUND: &str = "četvoro";

// The prepositions by the case they govern
#[rustfmt::skip]
const WITH_GENITIVE: &[&str] = &[
    "od", "do", "iz", "bez", "zbog", "oko", "kod", "pored", "blizu", "između", "izmedju", "poslije", "posle",
    "nakon", "prije", "pre", "osim", "radi", "tijekom", "tokom", "protiv", "ispod", "iznad", "ispred", "iza",
    "preko", "kraj", "pokraj", "umjesto", "umesto", "mimo", "duž", "putem", "pomoću", "unutar",
    "izvan", "van", "nasuprot", "usred", "sred", "s", "sa",
];
const WITH_LOCATIVE: &[&str] = &["u", "na", "o", "pri", "po"];
const WITH_DATIVE: &[&str] = &["prema", "k", "ka", "usprkos", "unatoč"];
const WITH_INSTRUMENTAL: &[&str] = &["s", "sa", "pred", "pod", "nad", "za", "među", "medju"];

/// The words of degree that may stand between a preposition and its number
/// (prije otprilike 1 minute, za samo 1 minutu).
#[rustfmt::skip]
const APPROXIMATELY: &[&str] = &[
    "otprilike", "približno", "priblizno", "samo", "cca", "tek", "gotovo", "skoro", "barem", "bar", "svega",
    "najmanje", "najviše", "najvise", "čak", "cak", "još", "jos", "maksimalno", "minimalno",
];

/// The words after which a number counts nothing, and the commonest verbs.
#[rustfmt::skip]
const NOT_COUNTED: &[&str] = &[
    "i", "ili", "te", "pa", "a", "ali", "je", "su", "sam", "si", "smo", "ste", "bi", "će", "ću", "ćeš",
    "ćemo", "ćete", "ni", "ne", "da", "li", "se", "ga", "mu", "joj", "im", "ih", "nas", "vas", "od", "do",
    "u", "na", "za", "s", "sa", "o", "po", "pri", "kod", "iz", "bez", "pod", "nad", "pred", "među", "kroz",
    "prema", "plus", "minus", "puta", "posto", "odsto", "više", "manje", "oko", "otprilike", "samo", "već",
    "još", "opet", "ujutro", "navečer", "uvečer", "uveče", "popodne", "poslijepodne", "poslepodne",
    "danas", "sutra", "jučer", "juče", "sada", "sad", "tada", "onda", "ovdje", "ovde", "tamo", "tu", "gdje",
    "gde", "kako", "kada", "kad", "zašto", "jer", "ako", "dok", "nego", "kao", "čak", "isto", "tako",
    "također", "takođe", "zato", "dakle", "naime", "možda", "valjda", "sigurno", "vrlo", "jako", "puno",
    "mnogo", "malo", "dosta", "previše", "premalo", "bar", "barem", "čim", "tek", "upravo", "uopće",
    "uopšte", "zatim", "potom", "ipak", "inače", "dalje", "ponovo", "ponovno", "jedan", "dva", "tri",
    "četiri", "pet", "šest", "sedam", "osam", "devet", "deset", "sto", "tisuću", "hiljadu", "milijun",
    "milion", "ima", "nema", "biti", "bio", "bila", "bilo", "bili", "bile", "jest", "nije", "nisu",
    "jesu", "jesam", "nisam", "budu", "bude", "mogu", "može", "treba", "mora", "moraju", "hoće",
    "jedno", "jedna", "dvije", "dve", "oba", "obje", "obe", "svaki", "svaka", "svako", "svi", "sve", "sva",
];

/// The labels a number names (stranica 2, slika 2): the plain form.
#[rustfmt::skip]
const LABELS: &[&str] = &[
    "stranica", "stranici", "strana", "strani", "slika", "slici", "sliku", "tablica", "tablici", "tabela",
    "tabeli", "grupa", "grupi", "skupina", "skupini", "članak", "članku", "član", "članu", "točka",
    "točki", "tačka", "tački", "stavak", "stavku", "stav", "stavu", "verzija", "verziji", "inačica",
    "inačici", "kanal", "kanalu", "broj", "broju", "napomena", "napomeni", "prilog", "prilogu", "faza",
    "fazi", "korak", "koraku", "element", "red", "redu", "redak", "retku", "stupac", "stupcu", "kolona",
    "koloni", "kartica", "kartici", "gumb", "gumbu", "dugme", "dugmetu", "datoteka", "datoteci", "mapa", "mapi",
    "razina", "razini", "nivo", "nivou", "dio", "deo", "dijelu", "delu", "ulica", "ulici", "cesta", "cesti",
    "linija", "liniji", "autobus", "tramvaj", "soba", "sobi", "kat", "katu", "sprat", "spratu", "poglavlje",
    "poglavlju", "lekcija", "lekciji", "zadatak", "zadatku", "pitanje", "pitanju", "odgovor", "model", "tip",
    "tipka", "tipku", "taster", "pritisni", "pritisnite", "odaberi", "odaberite", "izaberi", "izaberite",
    "unesi", "unesite", "upiši", "upišite", "klikni", "kliknite", "dodirni", "dodirnite",
    // (the review of 2026-12-25, ISSUES.md I-149; not in the other cases, u
    // sezoni 2 pobjede)
    "opcija", "igrač", "korisnik", "epizoda", "sezona", "zaslon", "ekran", "monitor", "uređaj", "primjer", "primer",
    "terminal", "profil", "scena", "peron", "modul", "scenarij", "scenario", "varijanta", "slot", "port",
];

/// What has a number of two parts, a section or a mark, by the stems of the
/// words: slika 3.4., u dijelu 6.1., ocjena 4.5. (ISSUES.md I-142).
#[rustfmt::skip]
const DECIMAL_LABELS: &[&str] = &[
    "poglavlj", "potpoglavlj", "odjeljak", "odjeljk", "odeljak", "odeljk", "odlomak", "odlomk", "članak", "člank",
    "član", "točk", "tačk", "slik", "tablic", "tabel", "primjer", "primer", "zadatak", "zadatk", "jednadžb",
    "jednačin", "formul", "grafikon", "dijagram", "stavak", "stavk", "prilog", "paragraf", "sekcij", "dijel", "revizij",
];

/// The sections in a form that is not a stem and an ending: dio 4.4., deo 4.4.
const DECIMAL_LABEL_FORMS: [&str; 9] =
    ["dio", "deo", "dela", "delu", "dijelovi", "dijelove", "delovi", "delove", "delovima"];

/// What is measured, whose number may also stand behind a copula: Ocjena je
/// 4.5., s prosjekom od 3.8.
#[rustfmt::skip]
const MEASURES: &[&str] = &[
    "ocjen", "ocen", "prosjek", "prosek", "indeks", "koeficijent", "faktor", "omjer", "vrijednost", "vrednost",
    "magnitud", "temperatur", "verzij", "inačic",
];

/// The endings of a case behind the stem of a label. Longer ones are another
/// word (slikanje 5.3., ocjenjivanje 5.3. are dates).
const LABEL_ENDINGS: [&str; 9] = ["", "a", "e", "i", "u", "o", "om", "em", "ju"];

fn is_one_of_stems(word: &str, stems: &[&str]) -> bool {
    stems.iter().any(|stem| word.strip_prefix(stem).is_some_and(|ending| LABEL_ENDINGS.contains(&ending)))
}

/// Whether the number at `start` belongs to a word before it that has a number
/// with a decimal point, so that 3.4. is no day and month.
fn is_labelled(t: Text, start: usize) -> bool {
    const COPULAS: &[&str] = &[
        "je", "iznosi", "iznosila", "iznosio", "iznosilo", "bila", "bio", "bilo", "od", "mu", "joj", "im", "mi", "nam",
        "vam", "tek", "samo", "oko",
    ];
    let mut prev = t.prev_word(start);
    let label = latin(&prev.word).to_lowercase();
    if is_one_of_stems(&label, DECIMAL_LABELS) || DECIMAL_LABEL_FORMS.contains(&label.as_str()) {
        // (na primjer 5.3. is a date)
        return !(label.starts_with("prim") && t.prev_word(prev.begin).word == "na");
    }
    for _ in 0..4 {
        let word = latin(&prev.word).to_lowercase();
        if !COPULAS.contains(&word.as_str()) {
            return is_one_of_stems(&word, MEASURES);
        }
        prev = t.prev_word(prev.begin);
    }
    false
}

/// The commonest words in -ite that are no command, from the frequencies of
/// hrLex and srLex 1.3 (CLARIN.SI, hdl 11356/1232, 11356/1233): these are 97 of
/// 100 of the nouns and adjectives so spelled.
#[rustfmt::skip]
const NOT_COMMANDS: &[&str] = &[
    "zaštite", "samozaštite", "različite", "vlastite", "kredite", "elite", "ispite", "redovite", "neredovite", "upite",
    "istinite", "neistinite", "učinkovite", "neučinkovite", "favorite", "plemenite", "cjelovite", "celovite",
    "zakonite", "nezakonite", "protuzakonite", "protivzakonite", "očite", "depozite", "orbite", "mješovite",
    "mešovite", "apetite", "profite", "duhovite", "osobite", "ljekovite", "lekovite", "grafite", "satelite",
    "rekvizite", "suite", "maštovite", "izrazite", "stanovite", "općenite", "parazite", "potrebite", "limite",
    "znamenite", "benefite", "naročite", "temeljite", "website", "gabarite", "darovite", "svite", "strahovite",
    "deficite", "glasovite", "bajkovite", "slikovite", "korjenite", "korenite", "okomite", "čestite", "ubojite",
    "valovite", "vječite", "večite", "izričite", "margarite", "slojevite", "kremšnite", "krempite", "maglovite",
    "tajnovite", "znakovite", "kamenite", "elektrolite", "vizite", "stjenovite", "stenovite", "silovite", "šumovite",
    "leukocite", "eritrocite", "trombocite", "limfocite", "razborite", "munjevite", "grčevite", "skrovite",
    "jezovite", "nitrite", "metabolite", "komite", "meteorite", "svojte", "megabajte", "gigabajte",
];

/// The commands to one person that begin a step, but those in -iraj, which are
/// a rule.
#[rustfmt::skip]
const COMMANDS: &[&str] = &[
    "otvori", "zatvori", "klikni", "odaberi", "izaberi", "unesi", "upiši", "pritisni", "dodirni", "pokreni",
    "zaustavi", "preuzmi", "provjeri", "proveri", "spremi", "sačuvaj", "snimi", "izbriši", "obriši", "uključi",
    "isključi", "postavi", "napiši", "pročitaj", "pogledaj", "idi", "dođi", "uzmi", "stavi", "nađi", "pronađi",
    "potvrdi", "prijavi", "odjavi", "registruj", "zalijepi", "zalepi", "izreži", "promijeni", "promeni", "dodaj",
    "ukloni", "pošalji", "podijeli", "podeli", "spoji", "poveži", "priključi", "ispiši", "učitaj", "vrati", "nazovi",
    "ponovi", "nastavi", "prebaci", "premjesti", "premesti", "označi", "prihvati", "odbij", "zapiši", "izvadi",
    "umetni", "okreni", "ostavi", "ohladi", "nareži", "zagrij", "zagrej", "operi", "osuši", "izmjeri", "izmeri",
    "riješi", "reši", "objasni", "navedi", "opiši", "usporedi", "uporedi", "zaokruži", "podvuci", "prevedi", "dopuni",
    "poredaj", "napravi", "pripremi", "ugasi", "upali", "podigni", "spusti", "povuci", "prikaži", "sakrij", "uredi",
    "sačekaj", "pričekaj", "nacrtaj", "skuhaj", "skuvaj", "ulij", "pomiješaj", "pomešaj", "resetuj", "preimenuj",
];

/// Whether a word is a command: otvorite, pokušajte, instaliraj, klikni. The
/// number before it is that of a step (1. otvorite aplikaciju) and counts
/// nothing (ISSUES.md I-146). Behind a preposition a command to one person is
/// the noun it is spelled like: u 1. prijavi.
fn is_command(prev: &str, word: &str) -> bool {
    if word.ends_with("ite") || word.ends_with("jte") {
        return word.len() >= 5 && !NOT_COMMANDS.contains(&word);
    }
    let governed =
        [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL].iter().any(|cases| cases.contains(&prev));
    !governed && (word.ends_with("iraj") || COMMANDS.contains(&word))
}

/// Whether a word is a verb whose ending is also a noun's, so that it is not
/// what 1 or 2 before it counts: igrač 1 pobjeđuje, epizoda 2 počinje, ekipa 1
/// pobijedila (ISSUES.md I-149). The endings are those of which nearly every
/// word in hrLex and srLex 1.3 is a verb; the nouns among them are named.
fn is_verb(word: &str) -> bool {
    const TAILS: [&str; 17] = [
        "uje", "uju", "činje", "daje", "staje", "znaje", "traje", "daju", "staju", "znaju", "avlja", "šava", "čava",
        "ćava", "država", "ira", "biva",
    ];
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "struje", "struju", "oluje", "oluju", "guje", "guju", "tuje", "tuju", "prodaje", "spoznaje", "staje",
        "država", "lira", "satira", "škira", "gira",
    ];
    #[rustfmt::skip]
    const VERBS: &[&str] = &[
        "može", "kaže", "kreće", "stiže", "briše", "piše", "šalje", "dobije", "otkrije", "prikaže", "počne", "krene",
        "nestane", "ostane", "postane", "prestane", "prijeđe", "pređe", "dođe", "uđe", "izađe", "zove", "neće", "skriva",
        "otkriva", "prikriva", "pokriva", "otvara", "zatvara", "odgovara", "stvara", "gleda", "čeka", "smatraju", "imaju",
        "počela", "završila", "izašla", "stigla", "pobijedila", "pobedila", "izgubila", "postala", "ostala", "dobila",
        "objavila", "pokazala", "imala",
    ];
    // (2 radiopostaje, 2 benzinske postaje)
    !NOUNS.contains(&word)
        && !word.ends_with("postaje")
        && (VERBS.contains(&word) || TAILS.iter().any(|tail| word.ends_with(tail)))
}

/// The feminine nouns in a consonant (i-stems), the commonest, singular and
/// the forms in -i; and every -ost, -est, -ad.
#[rustfmt::skip]
const FEMININE_I: &[&str] = &[
    "stvar", "riječ", "reč", "noć", "kost", "sol", "so", "krv", "ljubav", "smrt", "moć", "pomoć",
    "obitelj", "misao", "pamet", "kćer", "kći", "vlast", "oblast", "čast", "strast", "mast", "zob",
    "peć", "vijest", "vest", "savjest", "savest", "svijest", "svest", "propast", "korist", "pošast",
    "cijev", "cev", "ćud", "čeljust", "glad", "žeđ", "ravan", "raž", "nit", "zvijer", "zver", "laž",
    "čađ", "kap", "jesen", "večer", "ovlast", "narav", "nakit", "pogibelj", "vrst", "četvrt", "svrha",
    "stvari", "riječi", "reči", "noći", "kosti", "soli", "krvi", "ljubavi", "smrti", "moći", "pomoći",
    "obitelji", "misli", "pameti", "kćeri", "vlasti", "oblasti", "časti", "strasti", "masti", "peći",
    "vijesti", "vesti", "savjesti", "savesti", "svijesti", "svesti", "propasti", "koristi", "cijevi", "cevi",
    "ćudi", "čeljusti", "gladi", "žeđi", "ravni", "raži", "niti", "zvijeri", "zveri", "laži", "kapi",
    "jeseni", "večeri", "ovlasti", "naravi", "četvrti", "djeca", "deca", "braća", "braca", "gospoda",
];

fn is_feminine_i(next: &str) -> bool {
    FEMININE_I.contains(&next)
        || (next.ends_with("ost") && next.len() > 4)
        || (next.ends_with("osti") && next.len() > 5)
        || (next.ends_with("est") && next.len() > 4)
        || ["čeljad", "telad", "momčad", "unučad", "burad", "pilad"].contains(&next)
}

/// Masculine nouns in -o.
#[rustfmt::skip]
const MASCULINE_O: &[&str] = &[
    "auto", "radio", "kino", "euro", "evro", "video", "foto", "metro", "studio", "biro", "kimono", "torzo",
    "dinamo", "tango", "logo", "saldo", "konto", "tempo", "solo", "libreto", "kasino", "kazino",
];

/// Whether a word in -o is masculine: the nouns of [`MASCULINE_O`], and every one
/// in a vowel and -o (1. dio, jedan posao, videi are masculine, and so are the
/// participles, igrač 1 izgubio; ISSUES.md I-149). Misao is feminine.
fn is_masculine_o(next: &str) -> bool {
    MASCULINE_O.contains(&next) || ["ao", "eo", "io", "uo"].iter().any(|tail| next.ends_with(tail))
}

/// The neuter nouns in -e that do not end in -je: the rest of the words in -e
/// before a number are mostly feminine genitives (minute, ure, litre, mjere,
/// teme, karte, svađe, ulice), which the endings -me, -te, -re, -đe had taken
/// for neuters.
#[rustfmt::skip]
const NEUTER_E: &[&str] = &[
    "ime", "vrijeme", "vreme", "rame", "sjeme", "seme", "pleme", "tjeme", "vime", "breme", "dugme",
    "dijete", "dete", "tele", "pile", "mače", "pače", "unuče", "štene", "ždrijebe", "ždrebe", "uže",
    "more", "srce", "sunce", "lice", "proljeće", "proleće",
    "oruđe", "posuđe", "suđe", "zviježđe", "zvežđe", "drvce", "zrnce", "jajce", "smeće", "voće", "povrće",
    "drveće", "cvijeće", "cveće", "pruće",
    // (the review of 2026-12-25, ISSUES.md I-124)
    "prezime", "piće", "vijeće", "veće", "lišće", "raskršće", "raskrsće", "učešće", "pleće", "umijeće", "umeće",
    "otkriće", "pokriće", "nasljeđe", "nasleđe", "grožđe", "gvožđe", "prase", "jare", "june", "kuče", "goveče",
    "magare", "siroče", "dojenče", "blizanče", "ćebe", "parče", "đubre", "bure", "zvonce",
];

/// The feminine genitives in -je, -lje, -nje (not -ije), among the neuters
/// of those endings (polje, pitanje, znanje).
#[rustfmt::skip]
const FEMININE_JE: &[&str] = &[
    "zemlje", "nedjelje", "nedelje", "volje", "želje", "košulje", "postelje", "kuhinje", "vožnje",
    "trešnje", "svinje", "boje", "oluje", "staje",
];

/// Masculine nouns in -e (jedan finale).
#[rustfmt::skip]
const MASCULINE_E: &[&str] = &["finale", "rezime", "kafe", "bife", "dekolte", "pire", "žele", "atelje", "kanape"];

/// Whether a word in -e is a neuter noun: jedno dijete, jedno ime, jedno
/// polje, jedno igralište; but jedne minute, jedne zemlje.
fn is_neuter_e(next: &str) -> bool {
    // stoljeće, desetljeće, proljeće; stoleće, deceleće (not leće, the lens);
    // poduzeće, preduzeće; dostignuće, nadahnuće; poluvrijeme, nevreme
    const TAILS: [&str; 7] = ["ište", "ljeće", "oleće", "duzeće", "nuće", "vrijeme", "vreme"];
    NEUTER_E.contains(&next)
        || TAILS.iter().any(|tail| next.ends_with(tail))
        || (!next.ends_with("ije")
            && ["je", "lje", "nje"].iter().any(|tail| next.ends_with(tail))
            && !FEMININE_JE.contains(&next))
}

// The units written as abbreviations, by the gender of their noun
#[rustfmt::skip]
const MASCULINE_UNITS: &[&str] = &[
    "m", "cm", "mm", "dm", "km", "kg", "g", "dag", "dkg", "mg", "l", "dl", "cl", "ml", "hl", "kb", "mb", "gb",
    "tb", "pb", "hz", "khz", "mhz", "ghz", "w", "kw", "mw", "kwh", "mwh", "bar", "mbar", "px", "dpi", "fps",
    "bit", "bajt", "h", "eur", "usd", "din", "dinar", "cent", "lipa", "tisuću", "hiljadu",
];
const FEMININE_UNITS: &[&str] = &["min", "t", "s", "sek", "ms", "kn", "km"];

/// The months in the genitive, by their Croatian names ...
#[rustfmt::skip]
const MONTHS_CROATIAN: &[&str] = &[
    "siječnja", "veljače", "ožujka", "travnja", "svibnja", "lipnja", "srpnja", "kolovoza", "rujna",
    "listopada", "studenoga", "studenog", "prosinca",
];
/// ... and by the international ones of Serbian and Bosnian.
#[rustfmt::skip]
const MONTHS_INTERNATIONAL: &[&str] = &[
    "januara", "februara", "marta", "aprila", "maja", "juna", "jula", "avgusta", "augusta", "septembra",
    "oktobra", "novembra", "decembra",
];

fn is_month_genitive(word: &str) -> bool {
    MONTHS_CROATIAN.contains(&word) || MONTHS_INTERNATIONAL.contains(&word)
}

/// The stem of an ordinal from the last word of the cardinal (prvi, drugi,
/// treći, četvrti, peti, šesti, sedmi, osmi, deveti, deseti, jedanaesti,
/// dvadeseti, dvadeset prvi, stoti, dvjestoti, tisućiti / hiljaditi,
/// milijunti / milioniti).
fn ordinal_stem(token: &str) -> String {
    match token {
        "nula" => "nult".to_owned(), // u 0., 2. i 6. tjednu
        "jedan" | "jedna" | "jedno" => "prv".to_owned(),
        "dva" | "dvije" | "dve" => "drug".to_owned(),
        "tri" => "treć".to_owned(),
        "četiri" => "četvrt".to_owned(),
        "sedam" => "sedm".to_owned(),
        "osam" => "osm".to_owned(),
        _ if token.ends_with("sto") => format!("{token}t"),
        // dvesta: dvestot
        _ if token.ends_with("sta") => format!("{}ot", &token[..token.len() - 1]),
        _ if token.starts_with("tisuć") => "tisućit".to_owned(),
        _ if token.starts_with("hiljad") => "hiljadit".to_owned(),
        _ if token.starts_with("milijun") => "milijunt".to_owned(),
        _ if token.starts_with("milion") => "miliont".to_owned(),
        _ if token.starts_with("milijard") => "milijardit".to_owned(),
        // pet, šest, devet, deset, the teens, the tens
        _ => token.to_owned(),
    }
}

/// The regular feminine a-stems, by their stem, because the endings alone
/// cannot tell godinom or minutom from stolom: the singular oblique forms and
/// the plural of many everyday and UI nouns. Source: IHJJ Hrvatska školska
/// gramatika, Imenice, Brojevi.
#[rustfmt::skip]
const FEMININE_A: &[&str] = &[
    "godin", "minut", "sekund", "ur", "knjig", "sob", "osob", "stranic", "nagrad",
    "drzav", "držav", "kuć", "žen", "škol", "zgrad", "ulic", "slik", "poruk",
    "datotek", "map", "aplikacij", "verzij", "točk", "tačk", "grup", "skupin", "lig",
    "sezon", "vrst", "smjen", "smen", "knjiz", "ruc", "noz", "općin", "opštin", "opcin", "opstin",
];

/// The case ending of a noun of [`FEMININE_A`]: minute "e", minutom "om".
fn feminine_a_ending(word: &str) -> Option<&str> {
    for n in 1..=3.min(word.len().saturating_sub(1)) {
        let Some((stem, end)) = word.split_at_checked(word.len() - n) else { continue };
        if FEMININE_A.contains(&stem) && ["a", "e", "i", "u", "om", "o", "ama"].contains(&end) {
            return Some(end);
        }
    }
    None
}

/// The ordinal's ending before a feminine a-stem of [`FEMININE_A`]: lexical
/// identity avoids treating godinom as masculine.
fn feminine_ordinal_ending(word: &str, genitive: bool, instrumental: bool) -> &'static str {
    match feminine_a_ending(word) {
        Some("a") => {
            if genitive {
                "ih"
            } else {
                "a"
            }
        }
        Some("e") => "e",
        Some("i") if genitive => "ih",
        Some("i") => {
            if instrumental {
                "im"
            } else {
                "oj"
            }
        }
        Some("u") => "u",
        Some("om") => "Om", // feminine, including trećom
        Some("o") => "a",   // vocative: prva ženo
        Some("ama") => "im",
        _ => "",
    }
}

/// The ending of an ordinal before the word `next`, after the word `prev`:
/// "" keeps the cardinal.
fn ordinal_ending(prev: &str, next: &str) -> &'static str {
    #[rustfmt::skip]
    const BEFORE_SUBJECT: &[&str] = &[
        "je", "su", "bio", "bila", "bilo", "bili", "bit", "biti", "nije", "nisu", "i", "ili", "pa", "te", "a",
        "ali", "također", "takođe", "još", "kao", "to", "ta", "taj", "ovo", "ova", "ovaj", "samo", "zatim",
        "potom", "onda", "sada", "sad", "danas", "npr", "odnosno", "dakle", "naime", "već",
    ];
    if is_month_genitive(next) {
        return "og"; // sedmog listopada
    }
    if next.len() < 3 || NOT_COUNTED.contains(&next) || (next.ends_with("ti") && feminine_a_ending(next).is_none()) {
        return "";
    }
    if is_command(prev, next) {
        return "";
    }
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));
    let genitive = WITH_GENITIVE.contains(&prev);
    let locative = WITH_LOCATIVE.contains(&prev) || WITH_DATIVE.contains(&prev);
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    let after_subject = prev.is_empty() || BEFORE_SUBJECT.contains(&prev);
    // 2. dana, bol 3. stupnja: no feminine noun, whatever stands before them
    if !(genitive || locative || instrumental) && ORDINAL_GENITIVE.contains(&next) {
        return "og";
    }
    // godina alone can also be genitive plural (konac 80. godina).
    let years = next == "godina" && !after_subject;
    // minut is a masculine noun (s prvim minutom), not the feminine minuta
    if !years && !next.starts_with("minut") {
        let feminine = feminine_ordinal_ending(next, genitive, instrumental);
        if !feminine.is_empty() {
            return feminine;
        }
    }
    // The endings that show the case by themselves: u devedesetim godinama
    const BY_ENDING: [(&[&str], &str); 4] =
        [(&["og", "eg", "oga", "ega"], "og"), (&["im", "ima", "ama"], "im"), (&["ih"], "ih"), (&["oj", "ioj"], "oj")];
    if let Some(&(_, ending)) = BY_ENDING.iter().find(|(tails, _)| ends(tails)) {
        return ending;
    }
    if ends(&["om", "em"]) {
        return if instrumental {
            "im"
        } else if ends(&["om"]) {
            "om"
        } else {
            "em"
        };
    }
    if years && !genitive {
        return "ih"; // konac 80. godina
    }
    let either = |yes: bool, a: &'static str, b: &'static str| if yes { a } else { b };
    match last_digit(next) {
        b'a' if genitive => "og", // do trećeg razreda
        b'a' if locative || instrumental => "a",
        b'a' => either(after_subject, "a", "og"), // prva nagrada; odlomak trećeg članka
        b'e' if MASCULINE_E.contains(&next) => "i", // prvi finale
        b'e' => either(!genitive && is_neuter_e(next), "o", "e"), // prvo dijete; druge godine
        b'o' if is_feminine_i(next) => "a",       // prva misao
        b'o' => either(is_masculine_o(next), "i", "o"), // prvo mjesto; prvi auto, prvi dio
        b'u' => either(locative, "om", "u"),      // na prvom mjestu; prvu nagradu
        b'i' => either(locative, "oj", "i"),      // u prvoj godini; prvi koraci
        _ => either(is_feminine_i(next), "a", "i"), // prva stvar; treći članak
    }
}

/// The masculine nouns that stand in the genitive behind an ordinal at the head
/// of a phrase, where another word in -a is a feminine noun (2. nagrada;
/// ISSUES.md I-154).
const ORDINAL_GENITIVE: [&str; 15] = [
    "dana", "stupnja", "stepena", "razreda", "sata", "mjeseca", "meseca", "tjedna", "vijeka", "veka", "članka",
    "člana", "kata", "sprata", "ciklusa",
];

/// The words that join two ordinals of one phrase.
const JOINING: &[&str] = &["i", "ili", "te", "odnosno", "do"];

/// The word an ordinal counts whose period ends before `pos`: the next one, or
/// the one behind the letter of a class (3. b razreda).
fn counted_word(t: Text, pos: usize) -> String {
    latin(t.next_word(t.class_letter(pos).unwrap_or(pos)).word)
}

/// Whether the word behind a number of four digits shows what the number counts,
/// so that it is not a year on its own: 1995. godine, 1995. godište, 1000. put.
fn is_counted_year(number: &str, noun: &str) -> bool {
    const COUNTED: &[&str] =
        &["put", "gol", "dan", "nastup", "posjetitelj", "posetilac", "korisnik", "kupac", "primjerak", "primerak"];
    noun.starts_with("godi") && !noun.starts_with("godišnj") || number.ends_with("00") && COUNTED.contains(&noun)
}

/// The ending of a year without its noun, the feminine of "godine" in the case
/// the word before it asks for: klub je 1995. osnovan devedeset pete, u 1995. je
/// petoj, za 1995. planira petu (ISSUES.md I-144). "" behind what has a number
/// of its own (u članku 1244. stoji).
fn year_ending(t: Text, start: usize, end: usize) -> &'static str {
    let prev_raw = t.prev_word(start);
    let prev = latin(&prev_raw.word);
    let prev = prev.as_str();
    let numbered = ["član", "člank", "rezolucij", "zakon"].iter().any(|stem| prev.starts_with(stem));
    if LABELS.contains(&prev) && prev != "sezona" || numbered || t.has_before(prev_raw.end, "br.") {
        return "";
    }
    match prev {
        "u" | "o" | "po" | "pri" | "prema" | "k" | "ka" | "godini" | "sezoni" => "oj",
        "za" | "kroz" | "na" | "uz" | "niz" | "godinu" | "sezonu" => "u",
        "godina" | "sezona" => "a",
        // s 2010. na 2011., but u usporedbi s 2010.
        "s" | "sa" if latin(t.next_word(end + 1).word) == "na" => "e",
        "s" | "sa" | "pred" | "nad" | "pod" | "među" | "medju" | "godinom" | "sezonom" => "Om",
        _ => "e",
    }
}

/// The ending of an ordinal whose noun stands behind a later one: krajem 19. i
/// početkom 20. stoljeća (ISSUES.md I-151). Only with nouns of time and classes,
/// and only where the word before the ordinal shows its case; else "".
fn shared_ending(prev: &str, noun: &str) -> &'static str {
    #[rustfmt::skip]
    const PHASES: &[&str] = &[
        "krajem", "kraj", "kraja", "početkom", "početak", "početka", "sredinom", "sredina", "sredine", "sredinu",
        "koncem", "konac", "konca", "polovicom", "polovinom", "polovica", "polovina", "polovice", "polovine",
        "dio", "deo", "dijela", "dela", "dijelu", "delu", "kraju", "početku", "sredini",
        "ponedjeljak", "ponedeljak", "ponedjeljka", "ponedeljka", "utorak", "utorka", "srijeda", "srijede", "srijedu",
        "sreda", "srede", "sredu", "četvrtak", "četvrtka", "petak", "petka", "subota", "subote", "subotu", "nedjelja",
        "nedjelje", "nedjelju", "nedelja", "nedelje", "nedelju",
    ];
    const MASCULINE: [&str; 9] =
        ["stoljeć", "stoleć", "desetljeć", "vijek", "vek", "tjed", "razred", "mjesec", "mesec"];
    const FEMININE: [&str; 4] = ["nedjelj", "nedelj", "sedmic", "godin"];
    let is = |stems: &[&str]| stems.iter().any(|stem| noun.starts_with(stem));
    let feminine = is(&FEMININE);
    let month = is_month_genitive(noun);
    if !(feminine || month || is(&MASCULINE)) {
        return "";
    }
    if PHASES.contains(&prev) || WITH_GENITIVE.contains(&prev) && !WITH_INSTRUMENTAL.contains(&prev) {
        if feminine { "e" } else { "og" }
    } else if !month && ["u", "o", "po", "pri"].contains(&prev) {
        if feminine { "oj" } else { "om" }
    } else {
        ""
    }
}

/// Ordinals that commas and slashes join, in words, and the end of what they
/// take: prvi, drugi i treći razred, školske godine dvije tisuće dvadeset treće
/// (a short pause) dvije tisuće dvadeset četvrte. Nothing where nothing is
/// counted.
fn chain_words(r: &NumberReader, t: Text, i: usize, chain: &OrdinalChain) -> Option<(String, usize)> {
    // The last one is the day of a date: 24./25. 12. 2026.
    if !chain.years {
        let days = || chain.words(false, |number| ordinal(r, number, "og"));
        if let Some((end, groups)) = t.parse_date(chain.last) {
            let mut date = date_to_words(r, &groups, "og");
            let end = t.date_period_end(end, &mut date);
            return Some((days() + &date, end));
        }
        if let Some((words, end)) = short_date(r, t, chain.last, false) {
            return Some((days() + &words, end));
        }
    }
    let after = chain.end + usize::from(chain.dotted);
    let next = t.next_word(after);
    let goes_on = next.lowercase || t.class_letter(after).is_some();
    let noun = counted_word(t, after);
    let ending = if chain.years && !(goes_on && is_counted_year(chain.numbers[0], &noun)) {
        year_ending(t, i, chain.end)
    } else if goes_on {
        ordinal_ending(&latin(&t.prev_word(i).word), &noun)
    } else {
        ""
    };
    if ending.is_empty() {
        return None;
    }
    let mut words = chain.words(true, |number| ordinal(r, number, ending));
    if goes_on && next.begin == after {
        words.push(' ');
    }
    Some((words, if goes_on { after } else { chain.end }))
}

/// The left number of a range with a decimal and the "do" behind it, and where
/// the right one begins, which the loop reads: nula zarez pet do jedan ml. A
/// whole number is read with the noun, which a decimal has in the genitive
/// singular: jedna do jedan zarez pet godine, nula zarez pet do jedne žlice.
fn decimal_range(r: &NumberReader, t: Text, i: usize, range: &DecimalRange, prev_raw: &Prev) -> (String, usize) {
    let end = range.right.end;
    let next = t.next_word(end);
    let noun = if next.lowercase && next.begin > end { latin(next.word) } else { String::new() };
    let mut words = r.number_to_words(range.left.whole);
    if let Some(fraction) = range.left.fraction {
        words = if range.left.comma {
            decimal(r, range.left.whole, fraction)
        } else {
            words + r.separator_words(b'.') + &r.digit_group_to_words(fraction)
        };
    } else {
        agree(t, i, end, &mut words);
        // (as after 2: the genitive singular of the noun)
        one_of_range(&mut words, "2", &governing(t, prev_raw, &latin(&prev_raw.word)), &noun);
    }
    words += &Link::Dash.join();
    if range.right.fraction.is_none() && !noun.is_empty() {
        let mut right = r.number_to_words(range.right.whole);
        agree(t, i, end, &mut right);
        return (words + &right, end);
    }
    (words, range.right_begin)
}

/// A unit's sign at or after `pos` (spaces allowed), with its noun.
fn unit_at(t: Text, pos: usize) -> Option<UnitAt> {
    t.unit_at(pos, &UNITS, CELSIUS)
}

/// The combining stem of a compound with a number (jednosobni, dvogodišnji,
/// trogodišnja, četvorosobni, petodnevni, desetogodišnjica,
/// dvadesetogodišnjak, stogodišnjica) from the cardinal's words.
fn compound_stem(cardinal: &str) -> String {
    let token = last_token(cardinal);
    let last = &cardinal[token..];
    let stem = match last {
        "jedan" => "jedno".to_owned(),
        "dva" => "dvo".to_owned(),
        "tri" => "tro".to_owned(),
        "četiri" => FOUR_COMPOUND.to_owned(),
        "sedam" => "sedmo".to_owned(),
        "osam" => "osmo".to_owned(),
        _ if last.ends_with("sto") || last.ends_with("sta") => last.to_owned(),
        _ => format!("{last}o"),
    };
    format!("{}{stem}", &cardinal[..token]).replace(' ', "")
}

/// An ordinal with the adjectival ending the sentence asks for: prvi, prva,
/// prvo, prvog, prvom, prvim, prvih, prve, prvu, prvoj; treći, treće, trećeg,
/// trećem; dvadeset prvi (only the last word changes), stoti, tisućita,
/// dvije tisuće dvadeset šeste.
pub(crate) fn ordinal(r: &NumberReader, number: &str, ending: &str) -> String {
    if number.is_empty() {
        return String::new();
    }
    let mut words = r.number_to_words(strip_zeros(number));
    let token = last_token(&words);
    let stem = ordinal_stem(&words[token..]);
    let soft = ["ć", "č", "š", "ž", "j", "đ"].iter().any(|soft| stem.ends_with(soft));
    let ending = match ending {
        "o" if soft => "e",
        "og" if soft => "eg",
        "om" if soft => "em",
        "Om" => "om",
        _ => ending,
    };
    say(&mut words, token, &(stem + ending));
    words
}

/// An ordinal before a lowercase word, in the case the noun's ending and the
/// preposition before the number show; empty where nothing is counted, and
/// the cardinal stays. [start, end) are the digits, `after` the position
/// after the period.
pub(crate) fn ordinal_before(r: &NumberReader, t: Text, start: usize, end: usize, after: usize) -> String {
    let number = t.str(start, end);
    let next = t.next_word(after);
    let noun = counted_word(t, after);
    if number.is_empty()
        || strip_zeros(number) == "0"
        || next.word.is_empty()
        || next.word.bytes().any(|b| b.is_ascii_digit())
    {
        return String::new();
    }
    let prev = latin(&t.prev_word(start).word);
    let ending = if is_year(number) && !is_counted_year(number, &noun) {
        year_ending(t, start, end)
    } else if let Some(shared) = t.shared_noun(after, JOINING) {
        shared_ending(&prev, &latin(shared))
    } else {
        ordinal_ending(&prev, &noun)
    };
    if ending.is_empty() { String::new() } else { ordinal(r, number, ending) }
}

/// A number with a unit's sign: jedan euro, dva eura, pet eura, dvadeset jedan
/// euro, dvadeset dva eura, jedan stupanj, tri stupnja, pet stupnjeva Celzija,
/// jedan posto; the decimal takes the genitive singular.
pub(crate) fn count(r: &NumberReader, digits: &str, unit: &Unit, scale: &str) -> String {
    let clean = strip_zeros(digits).as_bytes();
    let teen = clean.iter().rev().nth(1) == Some(&b'1');
    let form = match clean.last() {
        Some(b'1') if !teen => unit.singular,
        Some(b'2'..=b'4') if !teen => unit.dual,
        _ => unit.genitive_plural,
    };
    format!("{} {form}{scale}", r.number_to_words(digits))
}

/// A decimal as the shared path reads it: "jedan zarez pet", up to two digits
/// after the comma as one number, more one by one, leading zeros as nula.
pub(crate) fn decimal(r: &NumberReader, whole: &str, fraction: &str) -> String {
    r.number_to_words(whole) + r.separator_words(b',') + &r.decimal_fraction(fraction)
}

/// jedan, jedna, jedno; dva, dvije (dve): the last word of a number agrees
/// with the noun after it in gender, and 1 in case after a preposition (jedna
/// kuća, jedno selo, jedan stol, jedna stvar; dvije kuće, dva stola, dvije
/// noći; s jednim prijateljem, u jednom satu, u jednoj godini, do jedne godine,
/// za jednu kunu; dvadeset jedna kuća, sto dvije kuće). Nothing counted keeps
/// jedan, dva: alone, in a list, before a sign, after a label (stranica 2),
/// glued to letters or a hyphen (T2, A-2), after a name (Pentium 2).
pub(crate) fn agree(t: Text, start: usize, end: usize, words: &mut String) {
    let token = last_token(words);
    let digit = match &words[token..] {
        "jedan" => 1,
        "dva" => 2,
        _ => return,
    };
    if let Some(form) = agreeing_form(t, start, end, digit) {
        say(words, token, form);
    }
}

fn agreeing_form(t: Text, start: usize, end: usize, digit: u8) -> Option<&'static str> {
    if start > 0 && (t.is_letter(start - 1) || t.at(start - 1) == b'-') || t.is_denominator(start) {
        return None;
    }
    let prev_raw = t.prev_word(start);
    if prev_raw.end >= 2 && matches!(t.at(prev_raw.end - 1), b'-' | b'/') && t.is_letter(prev_raw.end - 2) {
        return None;
    }
    let (prev, prev_capital) = latin_word(&prev_raw.word);
    let prev = prev.as_str();
    if (prev_capital && !starts_clause(if prev_raw.ahead > 0 { t.at(prev_raw.ahead - 1) } else { b'.' }))
        || LABELS.contains(&prev)
    {
        return None;
    }

    let next_raw = t.next_word(end);
    // Nothing, a mark or a glued letter
    if next_raw.word.is_empty() || next_raw.begin == end || next_raw.word.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    let next = latin(next_raw.word);
    let next = next.as_str();
    let is_unit = |unit: &str, units: &[&str]| units.contains(&unit.to_ascii_lowercase().as_str());
    // A capital: a name of either gender (2 Hrvata), unless a unit (MB)
    if !next_raw.lowercase
        && !next.is_empty()
        && !is_unit(next_raw.word, MASCULINE_UNITS)
        && !is_unit(next_raw.word, FEMININE_UNITS)
    {
        return None;
    }
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));

    if is_unit(next, MASCULINE_UNITS) {
        return None; // jedan kg, dva h
    }
    if is_unit(next, FEMININE_UNITS) {
        return Some(if digit == 1 { "jedna" } else { TWO_FEMININE }); // jedna min, dvije kn
    }
    if next.len() < 3
        || NOT_COUNTED.contains(&next)
        || (ends(&["ti"]) && feminine_a_ending(next).is_none())
        || is_verb(next)
    {
        return None;
    }

    // The preposition before a word of degree: prije otprilike 1 minute
    let governing = governing(t, &prev_raw, prev);
    let prev = governing.as_str();
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    let genitive = WITH_GENITIVE.contains(&prev) && !instrumental;
    let locative = WITH_LOCATIVE.contains(&prev) || WITH_DATIVE.contains(&prev);
    let tail = last_digit(next);
    let feminine_i = is_feminine_i(next);

    if digit == 2 {
        // Feminine before -e and the feminine i-stems (dvije kuće, dvije
        // noći), dva otherwise (dva stola, dva sela, dva dana)
        return (tail == b'e' || (tail == b'i' && feminine_i)).then_some(TWO_FEMININE);
    }
    // A feminine a-stem by its stem, whatever the preposition: jedne minute,
    // jednom minutom, jednoj minuti, za jednu minutu
    // minut is a masculine noun in Serbian (s jednim minutom, u jednom minutu):
    // only the genitive minute and the dative and locative minuti are
    // minuta's alone
    match feminine_a_ending(next).filter(|&end| end == "e" || end == "i" || !next.starts_with("minut")) {
        Some("e") => return Some("jedne"),
        Some("om") => return Some("jednom"),
        Some("i") => return Some("jednoj"),
        Some("u") => return Some("jednu"),
        _ => {}
    }
    Some(match tail {
        b'a' if (genitive || instrumental) && !ends(&["ima"]) => "jednog", // do jednog sata, s jednog mjesta
        b'e' if genitive => "jedne",                                       // od jedne godine
        b'u' if locative => "jednom",                                      // u jednom satu
        b'i' if locative => "jednoj",                                      // u jednoj godini
        _ if instrumental && ends(&["om", "em"]) => "jednim",              // s jednim prijateljem
        _ if ends(&["ima"]) => "jednim",
        b'a' => "jedna",                                    // jedna kuća
        b'o' if feminine_i => "jedna",                      // jedna misao
        b'o' if !is_masculine_o(next) => "jedno",           // jedno selo; jedan auto, jedan dio
        b'e' if MASCULINE_E.contains(&next) => return None, // jedan finale
        b'e' if is_neuter_e(next) => "jedno",               // jedno dijete
        b'e' => "jedne",                                    // jedne godine
        b'u' => "jednu",                                    // jednu kunu
        b'i' if feminine_i => "jedne",                      // jedne noći
        b'o' | b'i' => return None,
        _ if feminine_i => "jedna", // jedna stvar
        _ => return None,
    })
}

/// The gender of what a range counts.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

// The nouns whose gender in a range (1-5 žlica, 1-2 mjesta) the endings
// of `range_gender()` do not show. The endings and the words come from the
// genitives of hrLex 1.3 and srLex 1.3 (CLARIN.SI, hdl 11356/1232, 11356/1233),
// the commonest that are counted.
#[rustfmt::skip]
const MASCULINE_GENITIVE: &[&str] = &[
    "komada", "puta", "načina", "dokaza", "sukoba", "domaćina", "gospodina", "napada", "vitamina", "poteza",
    "kriterija", "auta", "srba", "biskupa", "zuba", "goluba", "termina", "proteina", "poraza", "korijena", "korena",
    "terena", "poreza", "kolegija", "nalaza", "otkaza", "prijelaza", "prelaza", "izraza", "vinograda", "fenomena",
    "saveza", "scenarija", "bazena", "teritorija", "jastuka", "iskaza", "magazina", "laboratorija", "aduta",
    "instituta", "ulaza", "izlaza", "kestena", "računa", "prikaza", "limuna", "stereotipa", "stupnja", "jelena",
    "prstena", "principa", "gena", "refrena", "kamena", "genija", "hobija", "kamina", "tipa", "majmuna", "obraza",
    "ispada", "nasada", "zapada", "toksina", "laptopa", "džepa", "sklopa", "skupa", "hljeba", "hleba", "dezena",
    "grebena", "sluga", "sustava", "sastava", "poena", "konja", "karabina", "zločina", "nastupa", "pristupa",
    "istupa", "proračuna", "obračuna", "sanduka", "unuka", "gumba", "pauka", "kaputa", "kukuruza", "nasipa", "otpada",
    "upada", "stepena", "prilaza", "izračuna", "teleskopa", "bioskopa", "ordena", "kaveza", "oklopa", "pokaza",
    "tornada", "tempa", "sapuna", "začina", "embrija", "žirija", "manekena", "astronauta", "statuta", "prolaza",
    "okruga", "taksija", "komšija", "biltena", "trokuta", "otkupa", "vuka", "alergena", "džipa", "stripa", "klipa",
    "magacina", "papa", "lumena", "vrganja", "gležnja", "bubnja", "tornja", "svežnja", "režnja", "plašta", "minuta",
];
#[rustfmt::skip]
const FEMININE_GENITIVE_PLURAL: &[&str] = &[
    "boja", "igara", "stranaka", "mjera", "mera", "banaka", "žrtava", "tona", "voda", "strana", "tema", "ideja",
    "priča", "prilika", "zvijezda", "zvezda", "ozljeda", "povreda", "točaka", "tačaka", "pobjeda", "pobeda",
    "ustanova", "osnova", "cesta", "sestara", "želja", "mreža", "djevojaka", "devojaka", "biljaka", "metoda", "ploča",
    "maraka", "cigareta", "prijava", "ponuda", "izjava", "milja", "kila", "guma", "grešaka", "pogrešaka", "medalja",
    "kultura", "predstava", "kamata", "struktura", "sila", "razlika", "oznaka", "karakteristika", "zona", "cipela",
    "tehnika", "šuma", "trka", "utrka", "žila", "ovaca", "kamera", "duša", "pojava", "rasprava", "kritika",
    "igračaka", "tableta", "glava", "uloga", "prepreka", "naočala", "boca", "lista", "poplava", "afera", "pčela",
    "stipendija", "snimaka", "rana", "zraka", "gljiva", "adresa", "ruža", "krava", "raketa", "hlača", "kvaliteta",
    "milijarda", "vila", "nula", "mačaka", "presuda", "kampanja", "budala", "čaša", "anketa", "skulptura",
    "katastrofa", "rijeka", "reka", "molekula", "granata", "gitara", "procedura", "obala", "kapsula", "kocaka",
    "olovaka", "zemalja", "nedjelja", "nedelja", "košulja", "karata", "pjesama", "pesama", "crkava", "trešanja",
    "višanja", "krušaka", "banana", "jagoda", "žarulja", "tura", "etaža", "garaža", "kava", "traka", "limenaka",
    "bilježaka", "beležaka", "ruku", "nogu", "torbi", "kazni", "funti", "majki", "lopti", "bitki", "kontrola",
    "tabela", "parcela", "dvorana", "kolona", "šetnja", "patika", "podjela", "podela", "ikona", "epoha", "uprava",
    "kazna", "uplata", "isplata", "kašika", "zastava", "nastava", "dostava", "epizoda", "plaža", "dozvola", "dlaka",
    "figura", "nota", "piramida", "komora", "žlijezda", "žlezda", "mrlja", "titula", "melodija", "komedija",
    "tragedija", "dijeta", "pilula", "klasa", "misa", "školjaka", "prijevara", "prevara", "uvreda", "nezgoda", "meta",
    "crta", "čizama", "pušaka", "opera", "greda", "karijera", "pošiljaka", "voćaka", "salata", "toaleta", "kornjača",
    "brošura", "palača", "kvota", "etiketa", "rubrika", "knjižara", "premijera", "fabrika", "biblioteka", "apoteka",
    "klinika", "kaseta", "fotelja", "zabrana", "formula", "rata", "republika", "vjera", "grana", "dama", "kanta",
    "cigara", "cifara", "numera", "lopata", "letava", "šljiva", "dasaka", "obloga", "sfera", "droga", "kostiju",
    "priprema", "reklama", "navika", "predrasuda", "posuda", "svađa", "krađa", "upala", "drama", "potvrda", "najava",
    "terasa", "zabava", "jama", "naprava", "pohvala", "provjera", "provera", "zaštita", "diploma", "gospođa",
    "orgulja", "kafa", "kesa", "pita", "litra", "pošta", "fronta", "debata", "konzola", "banda", "struja", "šaka",
    "roda", "smokava", "usana", "komponenata", "razmera", "njiva", "kafana", "pekara", "filijala", "snimka",
    "pantalona", "naočara", "para", "baka", "mama", "sorata", "iznimaka", "voćki",
];
#[rustfmt::skip]
const NEUTER_GENITIVE: &[&str] = &[
    "mjesta", "mesta", "sela", "jela", "djela", "dela", "slova", "lica", "jaja", "pisma", "pisama", "piva", "vina",
    "jutra", "ljeta", "leta", "stabla", "stabala", "krila", "okna", "vrata", "stoljeća", "stoleća", "desetljeća",
    "poduzeća", "preduzeća", "pića", "djeteta", "deteta", "vremena", "imena", "prezimena", "računala", "zrna",
    "vozila", "tijela", "tela", "pravila", "područja", "leđa", "usta", "pluća", "naselja", "načela", "bića", "ulja",
    "dobara", "sjedala", "sedala", "kola", "polja", "plovila", "razdoblja", "poglavlja", "obilježja", "obeležja",
    "goriva", "vijeća", "izvješća", "čuda", "vlakana", "svjetala", "svetala", "stopala", "plemena", "jezera",
    "otkrića", "drva", "stakala", "mjerila", "merila", "brda", "ramena", "koljena", "kolena", "zvona", "groblja",
    "vrela", "gnijezda", "gnezda", "dizala", "učila", "jedara", "rebara", "pera", "sredstava", "društava",
    "svojstava", "odijela", "odela", "sjemena", "semena", "mora", "očiju", "ušiju", "predgrađa", "tisućljeća",
    "stada", "doba", "tkiva", "sučelja", "ostrva", "ogledala", "glasila", "postolja", "oruđa", "oružja", "kolica",
    "gnojiva", "đubriva", "čudesa", "zrnaca",
];

/// The gender of the noun a range counts, from the form its right number asks
/// for: after 2 to 4 (`few`) the genitive singular of a masculine or a neuter
/// noun (dva dana, dva mjesta) or a feminine one in -e or -i (dvije godine, dvije
/// stvari), else the genitive plural (pet dana, pet godina, pet sekundi, pet
/// gostiju). A noun nothing is known of is masculine. By frequency this is
/// right for 96 of 100 genitive plurals in -a of hrLex and of srLex; the
/// feminine for every unknown one was right for 56 and 54 (ISSUES.md I-140).
fn range_gender(noun: &str, few: bool) -> Gender {
    const NEUTER: [&str; 6] = ["nja", "šta", "stva", "stava", "blja", "vlja"];
    const MASCULINE: [&str; 5] = ["ova", "eva", "juna", "dija", "ića"];
    #[rustfmt::skip]
    const FEMININE: [&str; 16] = [
        "ina", "ica", "ija", "una", "ena", "uta", "ada", "uga", "iga", "aga", "uka", "inja", "ća", "ba", "za", "pa",
    ];
    let ends = |tails: &[&str]| tails.iter().any(|tail| noun.ends_with(tail));
    // (minut is a masculine noun: MASCULINE_GENITIVE has its minuta)
    if FEMININE_UNITS.contains(&noun) {
        return Gender::Feminine;
    }
    match last_digit(noun) {
        b'a' => {}
        b'e' if few => return Gender::Feminine,
        b'i' if few || is_feminine_i(noun) || feminine_a_ending(noun).is_some() => return Gender::Feminine,
        b'i' | b'u' if FEMININE_GENITIVE_PLURAL.contains(&noun) => return Gender::Feminine, // torbi, ruku, kostiju
        b'u' if ["očiju", "ušiju"].contains(&noun) => return Gender::Neuter,
        _ => return Gender::Masculine,
    }
    if MASCULINE_GENITIVE.contains(&noun) {
        Gender::Masculine
    } else if NEUTER_GENITIVE.contains(&noun) {
        Gender::Neuter
    } else if !few && (feminine_a_ending(noun) == Some("a") || FEMININE_GENITIVE_PLURAL.contains(&noun)) {
        Gender::Feminine
    } else if noun.len() > 5 && ends(&NEUTER) && !(!few && noun.ends_with("inja")) {
        Gender::Neuter
    } else if few || noun.len() > 5 && ends(&MASCULINE) || !ends(&FEMININE) {
        Gender::Masculine
    } else {
        Gender::Feminine
    }
}

/// 1 and 2 at the end of the left number of a range: it is counted with the
/// noun in the form the right number asks for, so that form does not show its
/// own case and gender as it does behind a single number (ISSUES.md I-125,
/// I-140): jedan do dva dana, jedno do dva mjesta, jedna do dvije godine, jedan
/// do pet gostiju, dvije do pet godina. What a preposition asks for stays (od
/// jednog do dva sata, nakon jedne do pet godina), but the accusative is that of
/// the left number (za jednu do dvije godine). `governing` is the preposition.
fn one_of_range(words: &mut String, right: &str, governing: &str, noun: &str) {
    if noun.len() < 3 || NOT_COUNTED.contains(&noun) {
        return;
    }
    let token = last_token(words);
    let digits = right.as_bytes();
    let teen = digits.len() > 1 && digits[digits.len() - 2] == b'1';
    let few = !teen && matches!(last_digit(right), b'2'..=b'4');
    let gender = range_gender(noun, few);
    let genitive = WITH_GENITIVE.contains(&governing);
    let accusative = ["za", "kroz", "na", "u", "uz"].contains(&governing);
    let agreed = match &words[token..] {
        "dva" if !few && gender == Gender::Feminine => return say(words, token, TWO_FEMININE),
        "jedna" | "jedne" => true,
        // torbi, kazni: masculine by their ending, as sati and mjeseci are
        "jedan" => !few && FEMININE_GENITIVE_PLURAL.contains(&noun),
        "jednog" | "jednu" => !few || accusative, // za jedan do dva dana
        // u sekundi, na gostiju: the endings of the locative, but the genitive plural
        "jednoj" | "jednom" => !few && !(WITH_LOCATIVE.contains(&governing) && !accusative),
        _ => false,
    };
    if !agreed || few && genitive {
        return;
    }
    let form = if WITH_INSTRUMENTAL.contains(&governing) && !accusative {
        if few {
            return;
        }
        if gender == Gender::Feminine { "jednom" } else { "jednim" }
    } else if genitive {
        if gender == Gender::Feminine { "jedne" } else { "jednog" }
    } else {
        match gender {
            Gender::Masculine => "jedan",
            Gender::Neuter => "jedno",
            Gender::Feminine if accusative => "jednu",
            Gender::Feminine => "jedna",
        }
    };
    say(words, token, form);
}

/// The preposition that governs the number after `prev`: that word itself, or
/// the one before a word of degree (prije otprilike 1 minute).
fn governing(t: Text, prev_raw: &Prev, prev: &str) -> String {
    if APPROXIMATELY.contains(&prev) { latin(&t.prev_word(prev_raw.begin).word) } else { prev.to_owned() }
}

/// The end of what makes the number that ends at `end` a count of times: 2x,
/// 2×, 2-puta.
fn times_at(t: Text, end: usize) -> Option<usize> {
    compound_word(t, end).filter(|(word, _)| word.starts_with("put")).map(|(_, stop)| stop).or_else(|| t.times_end(end))
}

/// The word written on by a hyphen to the number that ends at `end`, and its
/// end: 2-godišnji, 5-dnevni.
fn compound_word(t: Text, end: usize) -> Option<(String, usize)> {
    if t.at(end) != b'-' || !t.lowercase_at(end + 1) {
        return None;
    }
    let mut stop = end + 1;
    while stop < t.len() && t.is_word(stop) && !t.is_digit(stop) {
        stop += 1;
    }
    let word = latin(t.str(end + 1, stop));
    (word.starts_with("put") || word.len() >= 4 && !t.is_digit(stop)).then_some((word, stop))
}

/// A date without a year at `pos`: 7. 10., 7.10., 05.03. (sedmog desetog). Two
/// ordinals written apart before a conjunction are an enumeration (1. 2. i
/// 3. mjesto), unless another date follows it (od 1. 12. do 5. 12., 7. 10.
/// i 8. 10.); written together they are a date (od 1.12. do 5.12.). The words,
/// in the nominative when the date names the day (Danas je sedmi deseti), and
/// the end of what they take.
fn short_date(r: &NumberReader, t: Text, pos: usize, nominative: bool) -> Option<(String, usize)> {
    let date = t.parse_day_month(pos)?;
    // Ocjena je 4.5., slika 3.4. prikazuje: the point of a decimal
    if date.month == date.day_end + 1 && is_labelled(t, pos) {
        return None;
    }
    let next = t.next_word(date.month_end + 1);
    if next.lowercase
        && ["i", "ili", "do", "te", "odnosno", "pa"].contains(&latin(next.word).as_str())
        && date.month != date.day_end + 1
        && !t.date_at(t.skip_spaces(next.end))
    {
        return None;
    }
    let ending = if nominative { "i" } else { "og" };
    let mut words = join_parts([
        ordinal(r, t.str(pos, date.day_end), ending),
        ordinal(r, t.str(date.month, date.month_end), ending),
    ]);
    if let Some(second) = t.next_date_after_slash(date.month_end) {
        return Some((words + &part_break(), second)); // u noći 31.12./1.1.
    }
    if !next.lowercase {
        return Some((words, date.month_end));
    }
    if next.begin <= date.month_end + 1 {
        words.push(' ');
    }
    Some((words, date.month_end + 1))
}

/// A full date: the day and the month as ordinals with `ending`, the year as
/// the feminine ordinal of "godine" (sedmog desetog dvije tisuće dvadeset
/// šeste).
pub(crate) fn date_to_words(r: &NumberReader, groups: &[&str; 3], ending: &str) -> String {
    join_parts([ordinal(r, groups[0], ending), ordinal(r, groups[1], ending), ordinal(r, groups[2], "e")])
}

/// Whether an en dash or an em dash stands at `pos`.
fn dash_at(t: Text, pos: usize) -> bool {
    t.has(pos, "\u{2013}") || t.has(pos, "\u{2014}")
}

/// The Serbian constructs at position `i` (a digit)
/// that the shared loop does not know: a minus, a date in the case the
/// sentence asks for, a time written with a period, a range, thousands with
/// spaces or periods, a number compounded with a word (2-godišnji), a unit's
/// noun. Writes the words into `out` and returns the end of what it consumed,
/// or nothing to leave the number to the shared paths. `in_range`: the right
/// side of a range, whose context the left side has already read.
pub(crate) fn number_at(r: &NumberReader, t: Text, i: usize, out: &mut Out, in_range: bool) -> Option<usize> {
    let length = t.len();
    let end = t.digits_end(i);
    let digits = t.str(i, end);
    let leading_zero = t.at(i) == b'0' && end - i > 1;
    let value = small_value(digits);
    let prev_raw = t.prev_word(i);
    let (prev, prev_capital) = latin_word(&prev_raw.word);
    let prev = prev.as_str();
    let two_minutes_after = |pos: usize| pos + 2 < length && t.digits_end(pos + 1) == pos + 3;

    if !in_range {
        read_glued_minus(t, i, out);
    }
    if t.is_ip_address(i) {
        return None; // group by group
    }
    // A leading zero is read digit by digit by the shared path (007, 0,5,
    // 01), except in a date or a time written with one: 07.10.2026., 05.03.,
    // u 08.30
    if leading_zero && !(end - i == 2 && t.at(end) == b'.') {
        return None;
    }

    // A range of two times: 8.30–16.00, 8:30–16:00
    if !in_range && matches!(t.at(end), b'.' | b':') && two_minutes_after(end) {
        let left_stop = end + 3;
        if dash_at(t, left_stop) && t.is_digit(left_stop + 3) {
            let (mut left, mut right) = (Out::default(), Out::default());
            if number_at(r, t, i, &mut left, true) == Some(left_stop)
                && let Some(stop) = number_at(r, t, left_stop + 3, &mut right, true)
            {
                out.0.extend(left.0);
                out.push_str(" do ");
                out.0.extend(right.0);
                return Some(stop);
            }
        }
    }

    // A full date: the day and the month as genitive ordinals, the year as
    // the feminine ordinal of "godine" (sedmog desetog dvije tisuće dvadeset
    // šeste); after "je" the nominative (Danas je sedmi deseti)
    // "Danas je 7. 10." names the day, the nominative; "Rođen je 7. 10." says
    // when, the genitive: only after danas je, datum je, to je ...
    const NAMES_THE_DAY: &[&str] =
        &["danas", "sutra", "jučer", "juče", "prekosutra", "prekjučer", "datum", "to", "ovo", "dan", "rok"];
    let nominative_date = prev == "je" && NAMES_THE_DAY.contains(&latin(&t.prev_word(prev_raw.begin).word).as_str());
    if let Some((date_end, groups)) = t.parse_date(i) {
        let mut words = date_to_words(r, &groups, if nominative_date { "i" } else { "og" });
        let date_end = t.date_period_end(date_end, &mut words);
        out.push_str(&words);
        return Some(date_end);
    }

    // The year after a month's name is the ordinal of "godine", as in a
    // numeric date: 7. listopada 2026. is sedmog listopada dvije tisuće
    // dvadeset šeste, with or without the period (it was the cardinal unless
    // "godine" followed; a listener's report of 2026-11-18)
    if !in_range
        && !leading_zero
        && end - i == 4
        && is_month_genitive(prev)
        && !t.is_separator_between_digits(end)
        && !matches!(t.at(end), b':' | b'-' | b'/')
        && !dash_at(t, end)
    {
        let mut words = ordinal(r, digits, "e");
        let year_end = t.date_period_end(end, &mut words);
        out.push_str(&words);
        return Some(year_end);
    }

    // A clock time with a colon: the shared path, 24:00 too
    if let Some((time_end, groups)) = t.parse_time(i) {
        if in_range {
            out.push_str(&r.time_to_words(&groups));
            return Some(time_end);
        }
        return None;
    }
    if digits == "24" && t.has(end, ":00") && !t.is_digit(end + 3) && t.at(end + 3) != b':' {
        out.push_str(&format!("dvadeset četiri{}nula nula", part_break()));
        return Some(end + 3);
    }

    // A time written with a period (u 8.30, od 8.30 do 16.00) in the context
    // of a time; 3.14 stays a decimal point read by name, 7.10. a date
    #[rustfmt::skip]
    const BEFORE_TIME: &[&str] = &[
        "u", "od", "do", "oko", "između", "izmedju", "iza", "prije", "pre", "poslije", "posle", "nakon",
        "točno", "tačno", "sati", "sat", "sata",
    ];
    #[rustfmt::skip]
    const AFTER_TIME: &[&str] = &[
        "h", "sati", "sat", "sata", "ujutro", "navečer", "uvečer", "uveče", "popodne", "poslijepodne",
        "poslepodne", "prijepodne", "prepodne",
    ];
    if end - i <= 2 && (0..=24).contains(&value) && t.at(end) == b'.' && two_minutes_after(end) {
        let minutes = t.str(end + 1, end + 3);
        let mm = small_value(minutes);
        let after = end + 3;
        let glued_more = matches!(t.at(after), b'.' | b',') && t.is_digit(after + 1);
        let colon_after = t.at(after) == b':';
        let next_raw = t.next_word(after);
        let date_like = t.at(after) == b'.' && prev != "u" && (1..=12).contains(&mm) && (1..=31).contains(&value);
        let ahead = prev_raw.ahead;
        let after_sada = prev == "je"
            && ahead >= 3
            && (t.bytes(ahead - 3, ahead).eq_ignore_ascii_case(b"sad")
                || (ahead >= 4 && t.bytes(ahead - 4, ahead).eq_ignore_ascii_case(b"sada")));
        let context = in_range
            || BEFORE_TIME.contains(&prev)
            || after_sada
            || (next_raw.lowercase
                && AFTER_TIME.contains(&latin(next_raw.word).as_str())
                && next_raw.begin <= after + 1);
        if mm <= 59 && (value < 24 || mm == 0) && !glued_more && !colon_after && !date_like && context {
            out.push_str(&r.time_to_words(&[digits, minutes]));
            return Some(after);
        }
    }

    // 1., 2. i 3. razred, 2023./2024.; 0,5-1 ml
    if !in_range {
        if let Some(chain) = t.ordinal_chain(i, JOINING)
            && let Some((words, stop)) = chain_words(r, t, i, &chain)
        {
            out.push_str(&words);
            return Some(stop);
        }
        if let Some(range) = t.decimal_range(i) {
            let (words, stop) = decimal_range(r, t, i, &range, &prev_raw);
            out.push_str(&words);
            return Some(stop);
        }
    }

    // A range: 1991.–2000., od 1991. do 2000., 2–3 dana, 15.–20. ožujka,
    // 3.–4. mjesto, u 7. i 8. razredu, 1991-2000, 10–15 %
    if !in_range {
        let dotted = t.at(end) == b'.' && !t.is_digit(end + 1);
        let mut c = end + usize::from(dotted);
        let sp = t.skip_spaces(c);
        let loose = dotted && matches!(t.at(sp + 1), b' ' | b'\t') && t.is_ascending_range(digits, sp);
        let link = if dash_at(t, sp) && (sp == c || dotted) {
            c = t.skip_spaces(sp + 3);
            Some(Link::Dash)
        } else if loose {
            // 10. - 15. svibnja, od 1. - 4. razreda (ISSUES.md I-126)
            c = t.skip_spaces(sp + 1);
            Some(Link::Dash)
        } else if t.at(c) == b'-' {
            // 2-3 dana; after an ordinal's period the hyphen stands for the
            // dash: 10.-15.11.2026., 3.-4. mjesto, 1991.-2000.
            c += 1;
            Some(Link::Hyphen)
        } else if dotted {
            let word = t.next_word(c);
            let joining = latin(word.word);
            (word.begin > c && word.lowercase && ["do", "i", "ili", "te", "odnosno"].contains(&joining.as_str())).then(
                || {
                    c = t.skip_spaces(word.end);
                    Link::Word(joining)
                },
            )
        } else {
            None
        };
        if let Some(link) = link.filter(|_| t.is_digit(c) && t.at(c) != b'0') {
            let right_end = t.digits_end(c);
            let right = t.str(c, right_end);
            let join = link.join();
            let noun_after =
                |end: usize| Some(t.next_word(end)).filter(|noun| noun.lowercase).map(|noun| latin(noun.word));
            // 500–1.000 kuna, 500-1.000 kuna: petsto do tisuću; the loop reads
            // the right number, as every one with its thousands set off
            if !dotted
                && t.thousands_range(digits, end) == Some(c)
                && let Some(right_end) = t.thousands_end(c, link.is_dash())
            {
                let mut words = r.number_to_words(digits);
                agree(t, i, right_end, &mut words);
                let noun = noun_after(right_end).unwrap_or_default();
                one_of_range(&mut words, t.str(c, right_end), &governing(t, &prev_raw, prev), &noun);
                out.push_str(&(words + &join));
                return Some(c);
            }
            if matches!(link, Link::Hyphen)
                && !dotted
                && (small_value(right) <= value
                    || right_end - c > 4
                    || !(end - i <= 2 || (end - i == 4 && right_end - c == 4)))
            {
                return None;
            }
            // Ordinals: both numbers have their period, or the second alone,
            // which is then the first one's too (5-7. listopada, 1–4. razred,
            // 5–7. 10. 2026.; ISSUES.md I-138)
            if dotted || small_value(right) > value {
                if let Some((date_end, groups)) = t.parse_date(c) {
                    let mut date = date_to_words(r, &groups, "og");
                    let date_end = t.date_period_end(date_end, &mut date);
                    out.push_str(&(ordinal(r, digits, "og") + &join + &date));
                    return Some(date_end);
                }
                if let Some((words, stop)) = short_date(r, t, c, false) {
                    out.push_str(&(ordinal(r, digits, "og") + &join + &words));
                    return Some(stop);
                }
                if t.at(right_end) == b'.' && !t.is_digit(right_end + 1) {
                    let noun_raw = t.next_word(right_end + 1);
                    let noun = counted_word(t, right_end + 1);
                    let years = is_year(digits) && is_year(right) && !is_counted_year(right, &noun);
                    if (noun_raw.lowercase || t.class_letter(right_end + 1).is_some()) && right_end - c <= 4 {
                        let after = right_end + 1;
                        let ending = if is_month_genitive(&noun) {
                            "og"
                        } else if years {
                            if matches!(link, Link::Word(_)) { year_ending(t, i, right_end) } else { "e" }
                        } else {
                            ordinal_ending(prev, &noun)
                        };
                        if ending.is_empty() && loose {
                            return None; // nothing counted: a dash between two sentences
                        }
                        if !ending.is_empty() || dotted {
                            let (left_words, right_words) = if ending.is_empty() {
                                (r.number_to_words(digits), r.number_to_words(right))
                            } else {
                                (ordinal(r, digits, ending), ordinal(r, right, ending))
                            };
                            out.push_str(&(left_words + &join + &right_words));
                            if !matches!(t.at(after), b' ' | b'\t') {
                                out.push(b' ');
                            }
                            return Some(after);
                        }
                    }
                    // Two years, nothing counted after them: od 1991. do 2000.
                    // (tisuću devetsto devedeset prve do dvije tisućite godine)
                    if dotted && end - i == 4 && right_end - c == 4 {
                        // u 2002. i 2003.; behind a dash as from one to the other
                        let ending = if matches!(link, Link::Word(_)) { year_ending(t, i, right_end) } else { "e" };
                        let ending = if ending.is_empty() { "e" } else { ending };
                        out.push_str(&(ordinal(r, digits, ending) + &join + &ordinal(r, right, ending)));
                        return Some(right_end); // the period ends the sentence as before
                    }
                }
                if dotted {
                    return None;
                }
            }
            if matches!(t.at(end), b'.' | b',') || t.is_separator_between_digits(right_end) {
                return None;
            }
            let mut left_words = r.number_to_words(digits);
            if let Some((unit, unit_end, scale)) = unit_at(t, right_end) {
                out.push_str(&(left_words + &join + &count(r, right, unit, scale)));
                return Some(unit_end);
            }
            let mut right_words = r.number_to_words(right);
            // What a single number is written on to (2x, 2-dnevni) belongs to
            // both: dva do tri puta, dvodnevni do trodnevni (ISSUES.md I-139)
            if let Some(stop) = times_at(t, right_end) {
                out.push_str(&(left_words + &join + &right_words + " puta"));
                return Some(stop);
            }
            if let Some((word, stop)) = compound_word(t, right_end) {
                out.push_str(&(compound_stem(&left_words) + &word + &join + &compound_stem(&right_words) + &word));
                return Some(stop);
            }
            agree(t, i, right_end, &mut left_words);
            agree(t, i, right_end, &mut right_words);
            let noun = noun_after(right_end).unwrap_or_default();
            one_of_range(&mut left_words, right, &governing(t, &prev_raw, prev), &noun);
            out.push_str(&(left_words + &join + &right_words));
            return Some(right_end);
        }
    }

    // Not after another "N." (1. 2. 3.), which would be a list
    let in_list =
        prev.is_empty() && prev_raw.ahead >= 2 && t.at(prev_raw.ahead - 1) == b'.' && t.is_digit(prev_raw.ahead - 2);
    if !in_range
        && !in_list
        && let Some((words, stop)) = short_date(r, t, i, nominative_date)
    {
        out.push_str(&words);
        return Some(stop);
    }

    // Thousands separated by spaces or by periods (1 000, 1.000, 1.000.000,
    // 1.000,50; Hrvatski pravopis: the groups of three digits are set off
    // by a period or a space, the decimal mark is the comma): one number.
    // Not after a digit, a plus, a bracket or a slash (+385 91 123 4567),
    // not after telefon or broj, not after a name inside a sentence. Nor after
    // a zero, which makes the period a decimal point: 0.005 mg was read pet mg
    // (ISSUES.md I-135).
    if end - i <= 3 && !leading_zero && digits != "0" {
        #[rustfmt::skip]
        const TELEPHONE: &[&str] = &[
            "telefon", "telefona", "telefonu", "tel", "mob", "mobitel", "mobitela", "faks", "fax", "broj",
            "broju", "brojem", "žiro", "iban", "račun", "računa", "računu", "poštanski", "nazovite",
            "nazovi", "zovite", "zovi", "pozovite", "pozovi", "gsm",
        ];
        for spaced in [true, false] {
            let mut pos = end;
            let mut joined = digits.to_owned();
            let mut group_count = 0;
            while group_count < 4 {
                let next = if spaced { t.skip_spaces(pos) } else { pos + 1 };
                let separated = if spaced { next != pos } else { t.at(pos) == b'.' };
                if !separated || t.digits_end(next) != next + 3 {
                    break;
                }
                joined += t.str(next, next + 3);
                pos = next + 3;
                group_count += 1;
            }
            if group_count == 0 {
                continue;
            }
            let before_pos = t.blanks_begin(if prev.is_empty() { prev_raw.end } else { prev_raw.begin });
            let before = if before_pos > 0 { t.at(before_pos - 1) } else { b' ' };
            let phone = TELEPHONE.contains(&prev)
                || if prev.is_empty() {
                    before.is_ascii_digit() || matches!(before, b'+' | b')' | b'/')
                } else {
                    before.is_ascii_digit() || last_digit(prev).is_ascii_digit()
                };
            let after_name =
                prev_capital && !starts_clause(if prev_raw.ahead > 0 { t.at(prev_raw.ahead - 1) } else { b'.' });
            // These guards protect space-separated identifiers. A dotted
            // thousands group is still a number after a UI label (Stanje,
            // Račun); treating it as a phone made positive balances differ
            // from negative ones, whose minus hid the preceding label.
            // MP3 128 kbps: the number of a name glued to its letters is not
            // the first group of a number (the maintainer's report of
            // 2026-11-25 on MP3, MP4, ID3; it was "tri tisuće sto ...")
            // (the right number of a range, 10 000–15 000, is none of these)
            if (spaced && !t.after_dash(i) && (phone || after_name || t.after_letter(i)))
                || !t.may_follow_thousands(pos, spaced, [MASCULINE_UNITS, FEMININE_UNITS])
                || t.at(pos) == b':'
                || (t.at(pos) == b'.' && t.is_digit(pos + 1))
            {
                continue;
            }
            let (words, stop) = if t.at(pos) == b',' && t.is_digit(pos + 1) {
                // 1.000,50: the decimal comma after the thousands
                let fraction_end = t.digits_end(pos + 1);
                if t.is_separator_between_digits(fraction_end) {
                    continue;
                }
                let words = decimal(r, &joined, t.str(pos + 1, fraction_end));
                match unit_at(t, fraction_end) {
                    Some((unit, unit_end, scale)) => (format!("{words} {}{scale}", unit.genitive_singular), unit_end),
                    None => (words, fraction_end),
                }
            } else if let Some((unit, unit_end, scale)) = unit_at(t, pos) {
                (count(r, &joined, unit, scale), unit_end)
            } else if let Some(times_end) = t.times_end(pos) {
                (r.number_to_words(&joined) + " puta", times_end)
            } else if let Some(right) = t.thousands_range(&joined, pos) {
                // 1.000–2.000 ljudi: tisuću do dvije tisuće; the loop reads the
                // right number
                (r.number_to_words(&joined) + &Link::Dash.join(), right)
            } else {
                let mut words = r.number_to_words(&joined);
                agree(t, i, pos, &mut words);
                (words, pos)
            };
            out.push_str(&words);
            return Some(stop);
        }
    }

    // A number glued to x or compounded with a word by a hyphen: 2x dva puta,
    // 1x jedanput, 2-godišnji dvogodišnji, 3-godišnja trogodišnja,
    // 10-godišnjica desetogodišnjica, 5-dnevni petodnevni, 1-sobni jednosobni,
    // 4-sobni četverosobni, 20-godišnjak dvadesetogodišnjak
    if end - i <= 4 && !t.after_letter(i) && end < length {
        let cardinal = r.number_to_words(digits);
        if let Some(stop) = times_at(t, end) {
            out.push_str(&if digits == "1" { "jedanput".to_owned() } else { format!("{cardinal} puta") });
            return Some(stop);
        }
        if let Some((word, stop)) = compound_word(t, end) {
            out.push_str(&(compound_stem(&cardinal) + &word));
            return Some(stop);
        }
    }

    // A decimal with a unit's sign: 1,5 € jedan zarez pet eura, 0.500 °C nula
    // točka petsto stupnja Celzija
    if matches!(t.at(end), b',' | b'.') && t.is_separator_between_digits(end) {
        let fraction_end = t.digits_end(end + 1);
        if !t.is_separator_between_digits(fraction_end)
            && let Some((unit, unit_end, scale)) = unit_at(t, fraction_end)
        {
            let fraction = t.str(end + 1, fraction_end);
            let words = if t.at(end) == b',' {
                decimal(r, digits, fraction)
            } else {
                r.number_to_words(digits) + r.separator_words(b'.') + &r.digit_group_to_words(fraction)
            };
            out.push_str(&format!("{words} {}{scale}", unit.genitive_singular));
            return Some(unit_end);
        }
    }

    // A whole number with a unit's sign: 1 € jedan euro, 2 € dva eura, 5 °C
    // pet stupnjeva Celzija, 1 % jedan posto
    if !t.is_separator_between_digits(end)
        && let Some((unit, unit_end, scale)) = unit_at(t, end)
    {
        out.push_str(&count(r, digits, unit, scale));
        return Some(unit_end);
    }
    None
}

/// How Serbian reads numbers, as the number converter asks.
pub(crate) struct Numbers;

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn units(&self) -> &'static [Unit; 4] {
        &UNITS
    }

    fn home_country(&self) -> &'static str {
        "381"
    }

    fn decimal_comma(&self) -> &'static str {
        " zarez "
    }

    fn number_at(&self, r: &NumberReader, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        number_at(r, t, i, out, false)
    }

    fn agree(&self, t: Text, start: usize, end: usize, words: &mut String) {
        agree(t, start, end, words);
    }

    fn ordinal_before(&self, r: &NumberReader, t: Text, start: usize, end: usize, after: usize) -> String {
        ordinal_before(r, t, start, end, after)
    }

    fn is_command(&self, t: Text, start: usize, next: usize) -> bool {
        // (a year is no step: početka 2012. vrati)
        t.digits_end(start) - start <= 2 && is_command(&latin(&t.prev_word(start).word), &latin(t.next_word(next).word))
    }

    /// pet do deset eura, jedan zarez pet do dva eura.
    fn currency_range(&self, r: &NumberReader, _t: Text, _start: usize, range: &PriceRange) -> Option<String> {
        let number = |(whole, fraction): (&str, Option<&str>)| match fraction {
            Some(fraction) => decimal(r, whole, fraction),
            None => r.number_to_words(whole),
        };
        let right = match range.right {
            (_, Some(_)) => format!("{} {}", number(range.right), range.unit.genitive_singular),
            (whole, None) => count(r, whole, range.unit, ""),
        };
        Some(number(range.left) + &Link::Dash.join() + &right)
    }

    fn date_to_words(&self, r: &NumberReader, groups: &[&str; 3]) -> String {
        date_to_words(r, groups, "og")
    }

    /// The period after a date's year is the ordinal's: 10.11.2026. godine.
    fn date_takes_its_period(&self) -> bool {
        true
    }

    fn currency_amount(&self, r: &NumberReader, _t: Text, _start: usize, whole: &str, unit: &Unit) -> String {
        count(r, whole, unit, "")
    }

    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String {
        decimal(r, whole, fraction)
    }
}
