//! Croatian numerals in a sentence: the number words, the agreement of one
//! and two with the noun, ordinals in the noun's case, dates, ranges and the
//! nouns of the unit signs (prvo mjesto, na prvom mjestu, sedmog listopada,
//! jedna kuća, dvije kuće, jedan euro, dva eura, pet stupnjeva Celzija,
//! tisuću tristo sedamnaest).

use super::{metres, rulers, written_out};
use crate::text::numbers::cardinal::{Numerals, SOUTH_SLAVIC_SCALES, ScaleAgreement};
use crate::text::numbers::roman::{self, Centuries, Romans};
use crate::text::numbers::scan::{
    ChainLink, Decimal, DecimalRange, Link, Next, OrdinalChain, Out, Prev, Text, Unit, UnitAt, UnitRange, group_value,
    is_year, join_parts, last_digit, last_token, latin, latin_word, part_break, read_glued_minus, say, small_value,
    starts_clause, strip_zeros,
};
use crate::text::numbers::signs::SignWords;
use crate::text::numbers::spacing::RangeWords;
use crate::text::numbers::{Grammar, NumberReader, PriceRange};
use std::borrow::Cow;

/// The Croatian number words: 1 takes the singular of a scale word (jedan
/// milijun, tisuću), 2 to 4 its special plural (dva milijuna, dvije tisuće),
/// 5 and above, 0 and 11 to 19 the genitive plural (pet tisuća, pet
/// milijuna); one and two agree with the feminine scale words (dvije tisuće,
/// dvadeset jedna tisuća, dvije milijarde). Croatian has tisuća, milijun,
/// dvjesto.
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
    hundreds: ["", "sto", "dvjesto", "tristo", "četiristo", "petsto", "šesto", "sedamsto", "osamsto", "devetsto"],
    // The accusative for 1000 itself, the nominative plural for 2-4, the
    // genitive plural for 0 and 5-9
    thousand: ["tisuću", "tisuće", "tisuće", "tisuća"],
    million: ["lijun", "lijuna", "lijuna", "lijuna"],
    milliard: ["lijarda", "lijarde", "lijarde", "lijardi"],
    scales: SOUTH_SLAVIC_SCALES,
    feminine_thousand: true,
    ones_first: false,
    plural_after_compound_one: false,
    scale_agreement: ScaleAgreement::OneAndTwo { one: "jedna", two: "dvije" },
};

/// The nouns of %, €, $ and °.
static UNITS: [Unit; 4] = [
    Unit::counted("%", "posto", "posto", "posto", "posto"),
    Unit::counted("€", "euro", "eura", "eura", "eura").declined("euru", "eurom"),
    Unit::counted("$", "dolar", "dolara", "dolara", "dolara").declined("dolaru", "dolarom"),
    Unit::counted("°", "stupanj", "stupnja", "stupnjeva", "stupnja").declined("stupnju", "stupnjem"),
];

/// The scale of °C, in the genitive.
const CELSIUS: &str = " Celzija";

/// Two before a feminine noun.
const TWO_FEMININE: &str = "dvije";

/// Four in a compound: četverosobni.
const FOUR_COMPOUND: &str = "četvero";

/// The adjective of a percentage without its ending: sedamdesetopostotni.
const PERCENT_ADJECTIVE: &str = "postotn";

// The prepositions by the case they govern
#[rustfmt::skip]
const WITH_GENITIVE: &[&str] = &[
    "od", "do", "iz", "bez", "zbog", "oko", "kod", "pored", "blizu", "između", "izmedju", "poslije", "posle",
    "nakon", "prije", "pre", "osim", "radi", "tijekom", "tokom", "protiv", "ispod", "iznad", "ispred", "iza",
    "preko", "kraj", "pokraj", "umjesto", "umesto", "mimo", "duž", "putem", "pomoću", "unutar",
    "izvan", "van", "nasuprot", "usred", "sred", "s", "sa",
];
const WITH_LOCATIVE: &[&str] = &["u", "na", "o", "pri", "po"];
#[rustfmt::skip]
const WITH_DATIVE: &[&str] = &[
    "prema", "k", "ka", "usprkos", "uprkos", "unatoč", "sukladno", "saglasno", "shodno", "suprotno", "protivno",
    "podložno", "zahvaljujući", "slično",
];
const WITH_INSTRUMENTAL: &[&str] = &["s", "sa", "pred", "pod", "nad", "za", "među", "medju"];

/// The words of degree that may stand between a preposition and its number
/// (prije otprilike 1 minute, za samo 1 minutu).
#[rustfmt::skip]
const APPROXIMATELY: &[&str] = &[
    "otprilike", "približno", "priblizno", "samo", "cca", "tek", "gotovo", "skoro", "barem", "bar", "svega",
    "najmanje", "najviše", "najvise", "čak", "cak", "još", "jos", "maksimalno", "minimalno", "ukupno",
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
    // (Greška 401 prilikom prijave, u Formuli 1 tijekom sezone, Pošalji 1 putem SMS-a, MIG 21 kojim)
    "prilikom", "tijekom", "tokom", "putem", "krajem", "početkom", "sredinom", "polovicom", "koncem", "povodom",
    "jednom", "odjednom", "zaredom", "uglavnom", "većinom", "pritom", "osim", "međutim", "sasvim", "širom", "kojeg",
    "kojem", "kojim", "kojom", "kojoj", "kojih", "kojima",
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
];

/// Names that a number follows as after a label (igrač 1, uređaj 2; ISSUES.md
/// I-149), but that also stand before one that counts: Taj igrač 2 godine nije
/// igrao, Ekran 1 minutu ostaje uključen (I-160). Not in the other cases, u
/// sezoni 2 pobjede.
#[rustfmt::skip]
const NUMBERED_NAMES: &[&str] = &[
    "opcija", "igrač", "korisnik", "epizoda", "sezona", "zaslon", "ekran", "monitor", "uređaj", "primjer", "primer",
    "terminal", "profil", "scena", "peron", "modul", "scenarij", "scenario", "varijanta", "slot", "port", "tim",
    "ekipa", "momčad", "klub", "kupac", "vozač", "osoba",
];

/// What has a number of two parts, a section or a mark, by the stems of the
/// words: slika 3.4., u dijelu 6.1., ocjena 4.5. (ISSUES.md I-142).
#[rustfmt::skip]
const DECIMAL_LABELS: &[&str] = &[
    "poglavlj", "potpoglavlj", "odjeljak", "odjeljk", "odeljak", "odeljk", "odlomak", "odlomk", "članak", "člank",
    "članc", "član", "točk", "tačk", "točak", "tačak", "stavc", "odjeljc", "odeljc", "slik", "tablic", "tabel", "primjer", "primer", "zadatak", "zadatk", "jednadžb",
    "jednačin", "formul", "grafikon", "dijagram", "stavak", "stavk", "prilog", "paragraf", "sekcij", "dijel", "revizij",
];

/// The sections in a form that is not a stem and an ending: dio 4.4., deo 4.4.
/// The words for a version, whose number has two parts in a list too: u verzijama 3.1.
/// i 3.2.
const VERSIONS: &[&str] = &["verzij", "inačic", "različic"];

const DECIMAL_LABEL_FORMS: [&str; 9] =
    ["dio", "deo", "dela", "delu", "dijelovi", "dijelove", "delovi", "delove", "delovima"];

/// What is measured, whose number may also stand behind a copula: Ocjena je
/// 4.5., s prosjekom od 3.8.
#[rustfmt::skip]
const MEASURES: &[&str] = &[
    "ocjen", "ocen", "prosjek", "prosek", "indeks", "koeficijent", "faktor", "omjer", "vrijednost", "vrednost",
    "magnitud", "temperatur", "verzij", "inačic", "različic",
];

/// The endings of a case behind the stem of a label. Longer ones are another
/// word (slikanje 5.3., ocjenjivanje 5.3. are dates).
const LABEL_ENDINGS: [&str; 11] = ["", "a", "e", "i", "u", "o", "om", "em", "ju", "ama", "ima"];

fn is_one_of_stems(word: &str, stems: &[&str]) -> bool {
    stems.iter().any(|stem| word.strip_prefix(stem).is_some_and(|ending| LABEL_ENDINGS.contains(&ending)))
}

/// Whether the number at `start` belongs to a word before it that has a number
/// with a decimal point, so that 3.4. is no day and month. Its last period ends
/// before `stop`.
fn is_labelled(t: Text, start: usize, stop: usize) -> bool {
    const COPULAS: &[&str] = &[
        "je", "iznosi", "iznosila", "iznosio", "iznosilo", "bila", "bio", "bilo", "od", "mu", "joj", "im", "mi", "nam",
        "vam", "tek", "samo", "oko",
    ];
    let mut prev = t.prev_word(start);
    // (sukladno toč. 4.3. ovog Ugovora)
    if prev.word.is_empty() && t.has_before(prev.end, ".") {
        let short = latin(&t.prev_word(prev.end - 1).word).to_lowercase();
        if ABBREVIATED.contains(&short.as_str()) {
            return true;
        }
    }
    if let Some(first) = t.before_joined_decimal(&prev) {
        // (u točkama 3.1. i 3.2. ovog priloga)
        let label = latin(&first.word).to_lowercase();
        let plural = ["e", "i", "a"].iter().any(|tail| label.ends_with(tail));
        if plural && [DECIMAL_LABELS, VERSIONS].iter().any(|stems| is_one_of_stems(&label, stems)) {
            return true;
        }
    }
    let label = latin(&prev.word).to_lowercase();
    if is_one_of_stems(&label, DECIMAL_LABELS) || DECIMAL_LABEL_FORMS.contains(&label.as_str()) {
        // (na primjer 5.3. is a date)
        return !(label.starts_with("prim") && latin(&t.prev_word(prev.begin).word) == "na");
    }
    // With a word between, a decimal has its last period only at the end of a
    // sentence; a date also stands before a small letter and before another date:
    // Temperature od 5.3. do 10.3., Verzija je 5.3. objavljena. A version is of a
    // date: verzija od 5.3. (ISSUES.md I-162)
    let next = t.next_word(stop);
    // (5.3.–10.3., but Ocjena je 4.8. – najviša)
    let dash = t.behind_dash(next.begin).filter(|&end| next.begin == stop || t.is_digit(t.skip_spaces(end)));
    let ends = !next.lowercase && t.at(next.begin) != b'/' && dash.is_none();
    let behind = latin(next.word);
    let behind = behind.as_str();
    // Magnituda je bila 4.5. po Richteru, Verzija je 3.2. i dostupna je
    let goes_on = ["i", "a", "ili", "ali", "te", "pa"].contains(&behind) && !t.date_at(t.skip_spaces(next.end));
    let measured = ["po", "stupnja", "stupnjeva", "bodova", "boda"].contains(&behind);
    // Ocjena je 4.5. od mogućih 5., Verzija je 5.6. za Windows
    let valued = ["od", "na", "s", "sa", "što", "jer", "za", "prema"].contains(&behind);
    let (mut between, mut of, mut value) = (false, false, false);
    for _ in 0..4 {
        let word = latin(&prev.word).to_lowercase();
        if !COPULAS.contains(&word.as_str()) {
            // (Temperatura 24.12. bila je rekordna, Vrijednost 31.12. iznosila je 500 eura)
            let of_day = ["iznosila", "iznosio", "iznosilo", "bila", "bio", "bilo"].contains(&behind);
            let apart = between || word.starts_with("temperatur") || of_day;
            let numbered = is_one_of_stems(&word, &["magnitud", "koeficijent"])
                || measured
                || goes_on && !word.starts_with("temperatur")
                || valued && !["temperatur", "vrijednost", "vrednost"].iter().any(|stem| word.starts_with(stem))
                || of && is_one_of_stems(&word, &["ocjen", "ocen", "prosjek", "prosek"]);
            let dated = apart && !ends && !value && !numbered || of && is_one_of_stems(&word, &["verzij", "inačic"]);
            return is_one_of_stems(&word, MEASURES) && !dated;
        }
        between = true;
        of |= word == "od";
        // (no day: Vrijednost iznosi 4.8. i raste)
        value |= word.starts_with("iznosi") || ["tek", "samo", "oko"].contains(&word.as_str());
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
    "objavi", "sačekaj", "pričekaj", "nacrtaj", "skuhaj", "skuvaj", "ulij", "pomiješaj", "pomešaj", "resetuj", "preimenuj",
];

/// Whether a word is a command: otvorite, pokušajte, instaliraj, klikni. The
/// number before it is that of a step (1. otvorite aplikaciju) and counts
/// nothing (ISSUES.md I-146). Behind a preposition a command to one person is
/// the noun it is spelled like: u 1. prijavi.
fn is_command(prev: &str, word: &str) -> bool {
    if word.ends_with("ite") || word.ends_with("jte") {
        // (Do 15. pošaljite zahtjev: the day of a month, and no step)
        return !["do", "od"].contains(&prev) && word.len() >= 5 && !NOT_COMMANDS.contains(&word);
    }
    let governed =
        [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL].iter().any(|cases| cases.contains(&prev));
    // (u svojoj 1. objavi)
    !governed && !prev.ends_with("oj") && (word.ends_with("iraj") || COMMANDS.contains(&word))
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
    // Every noun and adjective of the two lexicons with one of the endings that is
    // not a verb more often (ISSUES.md I-159)
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "struje", "struju", "oluje", "oluju", "guje", "guju", "tuje", "tuju", "slavuje", "slavuju", "buržuje",
        "marakuje", "staje", "titraje", "vitraje", "napadaje", "vodostaje", "vodostaju", "radiopostaju",
        "prodaje", "prodaju", "maloprodaje", "maloprodaju", "veleprodaje", "veleprodaju", "rasprodaje", "rasprodaju",
        "preprodaje", "preprodaju", "pretprodaje", "pretprodaju", "kupoprodaje", "kupoprodaju", "primopredaje",
        "primopredaju", "veleizdaje", "veleizdaju", "spoznaje", "spoznaju", "samospoznaje", "samospoznaju",
        "zdravlja", "poglavlja", "potpoglavlja", "slavlja", "pravoslavlja", "svetosavlja", "podunavlja", "pomoravlja",
        "posavlja", "zaglavlja", "uzglavlja", "oglavlja", "lavlja", "mravlja", "kravlja",
        "mršava", "premršava", "lepršava", "šašava", "šava", "košava", "pjenušava", "penušava", "kovrčava",
        "sumnjičava", "grozničava", "sitničava", "iskričava", "kričava", "jezičava", "bačava", "mećava", "mišićava",
        "država", "paradržava", "superdržava", "kvazidržava", "naddržava",
        "obzira", "mira", "nemira", "turnira", "papira", "okvira", "manastira", "svemira", "sira", "odabira", "dodira",
        "šira", "najšira", "krumpira", "krompira", "suvenira", "pionira", "pastira", "arhipastira", "vampira",
        "leptira", "klavira", "glasovira", "uvertira", "šešira", "vira", "lektira", "lira", "satira", "škira", "gira",
        "prezira", "prijezira", "đumbira", "kurira", "manira", "sjekira", "sekira", "hira", "čira", "tanjira",
        "brigadira", "portira", "pira", "zbira", "kašmira", "peškira", "eliksira", "komandira", "žira", "furnira",
        "safira", "kavalira", "kefira", "vizira", "gejzira", "tapira", "revira", "manikira", "pedikira", "psaltira",
        "šimšira", "frotira", "oficira", "jugooficira", "podoficira", "valkira", "klistira", "lenjira", "porfira",
        "probira", "vezira", "orijentira", "kumira", "musketira", "đira", "postaju", "staju", "peraju", "fritaju",
        "beskraju", "titraju", "gutljaju", "doživljaju", "zagrljaju", "iskašljaju", "odsjaju", "pancira", "putira", "krojira", "bankira", "krstira", "šofira", "inženjira", "lavira", "emira", "fakira",
    ];
    // The commonest third persons of the present in the two lexicons that no noun
    // is spelled like, and participles
    #[rustfmt::skip]
    const VERBS: &[&str] = &[
        "može", "kaže", "kreće", "stiže", "briše", "piše", "šalje", "dobije", "otkrije", "prikaže", "počne", "krene",
        "nestane", "ostane", "postane", "prestane", "prijeđe", "pređe", "dođe", "uđe", "izađe", "zove", "neće", "skriva",
        "otkriva", "prikriva", "pokriva", "otvara", "zatvara", "odgovara", "stvara", "gleda", "čeka", "imaju",
        "počela", "završila", "izašla", "stigla", "pobijedila", "pobedila", "izgubila", "postala", "ostala", "dobila",
        "objavila", "pokazala", "imala", "osvojila", "igrala", "vodila", "napravila", "kupila", "došla", "rekla", "mogla",
        "trebala", "dala", "krenula", "najavila", "primila", "snimila", "prošla", "ušla", "otišla", "radila", "ispala",
        "preuzela", "ostvarila", "predstavila", "zabilježila", "zabeležila", "nastupila", "slavila",
        "ide", "tiče", "ističe", "potiče", "utječe", "utiče", "stječe", "stiče", "spominje", "pominje", "napominje",
        "smije", "sme", "pomaže", "pomogne", "raste", "reče", "nađe", "pronađe", "prođe", "brine", "uzme", "preuzme",
        "pokaže", "ukaže", "dokaže", "padne", "ispadne", "jede", "pije", "donese", "prenese", "predlaže", "nalaže",
        "ulaže", "polaže", "raspolaže", "slaže", "postiže", "podiže", "podigne", "stigne", "postigne", "pokreće",
        "pokrene", "okreće", "okrene", "razumije", "razume", "uspije", "uspe", "vuče", "povuče", "izvuče", "dovede",
        "provede", "proizvede", "potječe", "napiše", "potpiše", "pošalje", "nazove", "pozove", "veže", "umre",
        "prekine", "ukine", "proteže", "podupire", "odbije", "započne", "sjedne", "sedne", "skače", "pleše", "laže",
        "zna", "izgleda", "smatra", "zanima", "pruža", "sviđa", "vraća", "pripada", "spada", "dobija", "mijenja",
        "menja", "uzima", "preuzima", "zauzima", "prima", "osjeća", "oseća", "podsjeća", "podseća", "odvija",
        "izaziva", "predviđa", "čuva", "obuhvata", "prihvata", "definiše", "reguliše", "podrazumijeva", "podrazumeva", "zahtijeva", "razmišlja", "čita", "obuhvaća",
        "pretvara", "namjerava", "namerava", "sluša", "odbija", "dopušta", "ispunjava", "okuplja",
        "doživljava", "pjeva", "peva", "puca", "baca", "spaja", "izdvaja", "prihvaća", "zastupa", "izražava",
        "osvaja", "ubija", "preporuča", "napušta", "razmatra", "pojašnjava", "objašnjava", "provjerava", "proverava",
        "osigurava", "upozorava", "odobrava", "dozvoljava", "uklanja",
        "važi", "važe", "traju", "počinje", "počinju", "stižu", "postoji", "znači", "čini", "nalazi", "želi", "govori", "dolazi", "vidi", "vodi", "stoji",
        "traži", "navodi", "nudi", "donosi", "podnosi", "prenosi", "voli", "iznosi", "sadrži", "nosi", "drži",
        "vrijedi", "vredi", "ovisi", "zavisi", "prati", "služi", "slijedi", "sledi", "sastoji", "provodi", "sprovodi",
        "dovodi", "uvodi", "izvodi", "ulazi", "izlazi", "prolazi", "odlazi", "prelazi", "gubi", "vrši", "leži",
        "poziva", "zagovara", "skreće", "odražava", "snima", "otima",
        "troši", "štiti", "glasi", "omogući", "proizlazi", "doprinosi", "pridonosi", "jamči",
        "nastoji", "žali", "utvrdi", "stupi", "bavi", "odnosi",
        "mogu", "budu", "kažu", "idu", "pišu", "brišu", "dođu", "dobiju", "počnu", "smiju", "ističu", "zovu", "kreću",
        "rade", "žele", "nalaze", "čine", "dolaze", "govore", "traže", "nude", "sadrže", "provode",
        "donose", "ulaze", "prolaze", "slijede", "slede", "vrijede", "stupe", "stoje", "postoje",
    ];
    // The first persons, which look like the instrumental: Od 1. radim od kuće
    // (hrLex and srLex 1.3; ISSUES.md I-181)
    #[rustfmt::skip]
    const FIRST_PERSON: &[&str] = &[
        "mislim", "znam", "vidim", "moram", "želim", "kažem", "nemam", "volim", "vjerujem", "nadam", "verujem",
        "molim", "idem", "radim", "smatram", "pitam", "slažem", "govorim", "sjećam", "gledam", "osjećam", "razumem",
        "sećam", "pišem", "trebam", "bojim", "sumnjam", "razumijem", "očekujem", "čekam", "pretpostavljam", "čitam",
        "koristim", "osećam", "pričam", "čujem", "tražim", "razmišljam", "ponavljam", "odem", "dam", "pokušavam",
        "smijem", "zahvaljujem", "poznajem", "prodajem", "dođem", "kupim", "držim", "mrzim", "dajem", "vratim",
        "obožavam", "slušam", "priznajem", "nađem", "dobijem", "bavim", "sjetim", "uradim", "stavim", "vozim",
        "nosim", "pijem", "igram", "preporučam", "podsetim", "predlažem", "pratim", "uzmem", "jedem", "velim",
        "pogledam", "napravim", "spominjem", "napišem", "kupujem", "zovem", "shvaćam", "setim", "čestitam", "pozivam",
        "podržavam", "uživam", "dolazim", "dodam", "objasnim", "smem", "planiram", "cijenim", "cenim", "javim",
        "pomognem", "trudim", "počnem", "vraćam", "pročitam", "plaćam", "odgovorim", "shvatim", "pozdravljam",
        "poštujem", "uzimam", "krenem", "krećem", "zahvalim", "stavljam", "šaljem", "stojim", "priznam", "žalim",
        "platim", "vodim", "probam", "odlazim", "nalazim", "pamtim", "umem", "osjetim", "stignem", "stižem", "sjedim",
        "sedim", "završim", "završavam", "zamislim", "ulazim", "izlazim", "ostavljam", "postavljam", "postavim",
        "učim", "menjam", "mijenjam", "otvorim", "otvaram", "spavam", "nastavim", "zaboravim", "nastojim", "pokažem",
        "skidam", "ostajem", "uđem", "upoznam", "uspijem", "ostavim", "sanjam", "odgovaram", "biram", "počinjem",
        "dobivam", "ponovim", "promenim", "naglasim", "pokušam", "borim", "hodam", "prihvaćam", "računam", "naučim",
        "gubim", "glasam", "putujem", "trčim", "prihvatam", "razgovaram", "delim", "dijelim", "pronađem", "pošaljem",
        "prihvatim", "javljam", "pomičem", "selim", "slavim", "ručam", "kuham", "kuvam", "odmaram", "budem", "hoću",
        "imam",
    ];
    const FIRST_PERSON_TAILS: [&str; 6] = ["ujem", "iram", "avam", "amo", "emo", "imo"];
    const NO_VERBS: [&str; 9] = ["samo", "tamo", "ovamo", "onamo", "kamo", "demo", "memo", "dinamo", "mimo"];
    // The plurals: primjenjuju, otvaraju, imaju; not kraju, slučaju, tramvaju
    const PLURALS: [&str; 8] = ["avaju", "jaju", "maju", "naju", "raju", "itaju", "ataju", "ćaju"];
    // (2 radiopostaje, 2 benzinske postaje)
    !NOUNS.contains(&word)
        && !word.ends_with("postaje")
        && (VERBS.contains(&word)
            || FIRST_PERSON.contains(&word)
            || word.len() > 5
                && FIRST_PERSON_TAILS.iter().any(|tail| word.ends_with(tail))
                && !NO_VERBS.contains(&word)
            || TAILS.iter().any(|tail| word.ends_with(tail))
            || PLURALS.iter().any(|tail| word.len() > tail.len() + 1 && word.ends_with(tail)))
}

/// Whether `word` is the verb behind a number that stands after the word `prev`.
/// Behind a preposition or a possessive many are nouns: nakon 2. udaje, za njezinu
/// 2. udaju; and "poziva" is the verb only at the head: 7. poziva države članice.
fn is_predicate(prev: &str, word: &str) -> bool {
    let governed = [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL, &["kroz", "uz", "niz"]]
        .iter()
        .any(|prepositions| prepositions.contains(&prev));
    const NOUNS: [&str; 6] = ["udaje", "udaju", "izdaje", "izdaju", "predaje", "predaju"];
    is_verb(word)
        && !((governed || is_possessive(prev)) && NOUNS.contains(&word))
        && (word != "poziva" || prev.is_empty())
}

/// Whether a word says whose something is: svoj, njegovu, našoj.
fn is_possessive(word: &str) -> bool {
    const STEMS: [&str; 9] = ["svoj", "moj", "tvoj", "njegov", "njen", "njezin", "njihov", "naš", "vaš"];
    STEMS.iter().any(|stem| word.starts_with(stem))
}

/// The feminine nouns in a consonant (i-stems), the commonest, singular and
/// the forms in -i; and every -ost, -est, -ad.
#[rustfmt::skip]
const FEMININE_I: &[&str] = &[
    "stvar", "riječ", "reč", "noć", "kost", "sol", "so", "krv", "ljubav", "smrt", "moć", "pomoć",
    "obitelj", "misao", "pamet", "kćer", "kći", "vlast", "oblast", "čast", "strast", "mast", "zob",
    "peć", "vijest", "vest", "savjest", "savest", "svijest", "svest", "propast", "korist", "pošast",
    "cijev", "cev", "ćud", "čeljust", "glad", "žeđ", "ravan", "raž", "nit", "zvijer", "zver", "laž",
    "čađ", "kap", "jesen", "večer", "ovlast", "narav", "pogibelj", "vrst", "četvrt", "svrha",
    "stvari", "riječi", "reči", "noći", "kosti", "soli", "krvi", "ljubavi", "smrti", "moći", "pomoći",
    "obitelji", "misli", "pameti", "kćeri", "vlasti", "oblasti", "časti", "strasti", "masti", "peći",
    "vijesti", "vesti", "savjesti", "savesti", "svijesti", "svesti", "propasti", "koristi", "cijevi", "cevi",
    "ćudi", "čeljusti", "gladi", "žeđi", "ravni", "raži", "niti", "zvijeri", "zveri", "laži", "kapi",
    "jeseni", "večeri", "ovlasti", "naravi", "četvrti", "momčadi", "djeca", "deca", "braća", "braca", "gospoda",
    // (ISSUES.md I-176)
    "obavijesti", "bolesti", "povijesti", "pripovijesti", "ispovijesti", "ispovesti", "zapovijedi", "zapovedi",
    "zapovesti", "počasti", "blagodati",
    // (the commonest of hrLex and srLex 1.3 that were missing; ISSUES.md I-278)
    "dobit", "dobrobit", "skrb", "dob", "počast", "mladež", "ponoć", "zamisao", "pomisao", "zapovijed", "ispovijed",
    "propovijed", "srž", "napast", "sućut", "prevlast", "bojazan", "nemoć", "tvar", "divljač", "perad", "kokoš",
    "gamad", "blagodat", "obavest", "obavesti", "ponoći", "tvari", "srži", "propovijedi", "ispovijedi", "kokoši",
    "prevlasti",
];

/// The nominatives that look like other forms: kći like noći, mati like an infinitive
/// (ISSUES.md I-249).
const MOTHER_AND_DAUGHTER: [&str; 2] = ["kći", "mati"];

fn is_feminine_i(next: &str) -> bool {
    // protest, manifest, filmfest, azbest, interest: no feminine noun has these ends
    // (ISSUES.md I-247)
    const MASCULINE_TAILS: [&str; 5] = ["test", "fest", "best", "rest", "dest"];
    const MASCULINE: [&str; 6] = ["kvest", "digest", "kompost", "oprost", "prost", "nakit"];
    if MASCULINE.contains(&next) || MASCULINE_TAILS.iter().any(|tail| next.ends_with(tail)) {
        return false;
    }
    const VERBS: [&str; 5] = ["oprosti", "ugosti", "premosti", "ožalosti", "uprosti"];
    FEMININE_I.contains(&next)
        || (next.ends_with("ost") && next.len() > 4)
        || (next.ends_with("osti") && next.len() > 5 && !VERBS.contains(&next))
        || (next.ends_with("est") && next.len() > 4)
        || ["čeljad", "telad", "momčad", "unučad", "burad", "pilad"].contains(&next)
}

/// Whether a word in -ti is an infinitive or another verb: no noun counted there,
/// 2 minuti, 2 obavijesti (ISSUES.md I-176).
fn is_infinitive(word: &str) -> bool {
    // (Osoba 2 koristi alate)
    word == "koristi" || word.ends_with("ti") && feminine_a_ending(word).is_none() && !is_feminine_i(word)
}

/// The masculine nouns in -a, by their stems: jedan kolega, dva vođe (hrLex and srLex
/// 1.3; not those of either gender, izbjeglica, varalica; ISSUES.md I-186).
#[rustfmt::skip]
const MASCULINE_A: &[&str] = &[
    "koleg", "vođ", "tat", "pap", "ded", "gazd", "komšij", "sudij", "slug", "vojvod", "ubojic", "ubic",
    "samoubojic", "samoubic", "poslovođ", "računovođ", "knjigovođ", "strojovođ", "mašinovođ", "vojskovođ",
    "zborovođ", "predvođ", "mladoženj", "diplomat", "sportist", "nacionalist", "kolumnist", "patriot", "poet",
    "pristalic", "izdajic", "zanatlij", "kafedžij", "hodž", "čik", "vladik",
];

/// The case ending of a noun of [`MASCULINE_A`]: kolege "e", kolegom "om".
fn masculine_a_ending(word: &str) -> Option<&str> {
    ["om", "a", "e", "i", "u"]
        .into_iter()
        .find(|ending| word.strip_suffix(ending).is_some_and(|stem| MASCULINE_A.contains(&stem)))
}

/// Masculine nouns in -o.
#[rustfmt::skip]
const MASCULINE_O: &[&str] = &[
    "auto", "radio", "euro", "evro", "video", "foto", "metro", "studio", "biro", "kimono", "torzo",
    "dinamo", "tango", "logo", "saldo", "konto", "tempo", "solo", "libreto", "kasino", "kazino",
    // (the commonest of hrLex and srLex 1.3; ISSUES.md I-280)
    "nivo", "dečko", "ego", "moto", "maestro", "plato", "veto", "placebo", "libido", "embargo", "disko", "pikado",
    "korzo", "salto", "avokado", "geto", "sako", "eho", "depo", "loto", "vaterpolo", "karo", "libero", "rižoto",
    "espresso", "espreso", "torpedo", "tornado", "zeko", "medo", "pano", "fijasko", "casino", "bingo", "piano",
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
    // (ISSUES.md I-280)
    "izvješće", "izvešće", "izviješće", "hodočašće", "ušće", "došašće", "pričešće", "zapešće", "pravosuđe",
    "naslijeđe", "predgrađe", "zaleđe", "začeće", "desetleće", "biće", "novorođenče", "mladunče", "veče",
];

/// The feminine genitives in -je, -lje, -nje (not -ije), among the neuters
/// of those endings (polje, pitanje, znanje).
#[rustfmt::skip]
const FEMININE_JE: &[&str] = &[
    "zemlje", "nedjelje", "nedelje", "volje", "želje", "košulje", "postelje", "kuhinje", "vožnje",
    "trešnje", "svinje", "boje", "oluje", "staje",
];

/// Masculine nouns in -e (jedan rezime).
#[rustfmt::skip]
const MASCULINE_E: &[&str] = &[
    "rezime", "kafe", "bife", "dekolte", "pire", "žele", "atelje", "kanape", "dosje", "dosije", "kliše", "ataše",
    "kabare", "update", "file", "software", "smartphone", "remake", "upgrade", "website", "like",
    // (1 online tečaj: no noun, but no feminine one either)
    "online", "offline",
];
/// Nouns in -u and -i that keep their form: prvi intervju, na 1. derbi.
const MASCULINE_U: [&str; 6] = ["intervju", "šou", "guru", "haiku", "tofu", "kanu"];
#[rustfmt::skip]
const MASCULINE_I: [&str; 20] = [
    "derbi", "žiri", "kombi", "hobi", "remi", "taksi", "debi", "alibi", "lobi", "reli", "safari", "bikini", "viski",
    "ragbi", "zombi", "kivi", "parti", "cunami", "tsunami", "rijaliti",
];

/// Whether a word in -e is a neuter noun: jedno dijete, jedno ime, jedno
/// polje, jedno igralište; but jedne minute, jedne zemlje.
fn is_neuter_e(next: &str) -> bool {
    // stoljeće, desetljeće, proljeće; stoleće, deceleće (not leće, the lens);
    // poduzeće, preduzeće; dostignuće, nadahnuće; poluvrijeme, nevreme
    // prvo finale, drugo polufinale (the maintainer, 2026-12-29; ISSUES.md I-248)
    const TAILS: [&str; 8] = ["ište", "ljeće", "oleće", "duzeće", "nuće", "vrijeme", "vreme", "finale"];
    NEUTER_E.contains(&next)
        || TAILS.iter().any(|tail| next.ends_with(tail))
        || (!next.ends_with("ije")
            && ["je", "lje", "nje"].iter().any(|tail| next.ends_with(tail))
            && !FEMININE_JE.contains(&next))
}

// The units written as abbreviations, by the gender of their noun
#[rustfmt::skip]
const MASCULINE_UNITS: &[&str] = &[
    "m", "mikro", "cm", "mm", "dm", "km", "kg", "g", "dag", "dkg", "mg", "l", "dl", "cl", "ml", "hl", "kb", "mb", "gb",
    "tb", "pb", "hz", "khz", "mhz", "ghz", "w", "kw", "mw", "kwh", "mwh", "bar", "mbar", "px", "dpi", "fps",
    "bit", "bajt", "h", "eur", "usd", "din", "dinar", "cent", "tisuću", "hiljadu",
];
const FEMININE_UNITS: &[&str] = &["min", "t", "s", "sek", "ms", "kn", "km"];

/// Whether the abbreviation min stands for a masculine noun (Serbian minut).
const MASCULINE_MINUTE: bool = false;

/// The case the word before a number asks for, where the number and an abbreviated or
/// a written sign of a unit show it: prije jedne min, za jednu min, do jednog eura.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Governed {
    Nominative,
    Genitive,
    Locative,
    Accusative,
    Instrumental,
}

/// The case after the preposition `prev`.
fn governed_by(prev: &str) -> Governed {
    match prev {
        "za" | "na" | "po" | "kroz" | "uz" | "niz" => Governed::Accusative,
        _ if WITH_INSTRUMENTAL.contains(&prev) => Governed::Instrumental,
        _ if WITH_GENITIVE.contains(&prev) => Governed::Genitive,
        _ if WITH_LOCATIVE.contains(&prev) || WITH_DATIVE.contains(&prev) => Governed::Locative,
        _ => Governed::Nominative,
    }
}

/// jedan in the case and gender of the unit it counts.
fn one_of_unit(case: Governed, feminine: bool) -> &'static str {
    match (case, feminine) {
        (Governed::Nominative, true) => "jedna",
        (Governed::Accusative, true) => "jednu",
        (Governed::Genitive, true) => "jedne",
        (Governed::Locative, true) => "jednoj",
        (Governed::Instrumental, true) => "jednom",
        (Governed::Nominative | Governed::Accusative, false) => "jedan",
        (Governed::Genitive, false) => "jednog",
        (Governed::Locative, false) => "jednom",
        (Governed::Instrumental, false) => "jednim",
    }
}

/// The ordinal before min and sek: u petoj min, do devedesete min (ISSUES.md I-185).
fn unit_ordinal_ending(prev: &str, unit: &str) -> &'static str {
    match (governed_by(prev), unit == "min" && MASCULINE_MINUTE) {
        (Governed::Nominative, false) => "a",
        (Governed::Accusative, false) => "u",
        (Governed::Genitive, false) => "e",
        (Governed::Locative, false) => "oj",
        (Governed::Instrumental, false) => "Om",
        (Governed::Nominative | Governed::Accusative, true) => "i",
        (Governed::Genitive, true) => "og",
        (Governed::Locative, true) => "om",
        (Governed::Instrumental, true) => "im",
    }
}

/// Whether the s behind a number is the preposition and no seconds: soba za 2 s
/// doručkom, 2:1 s 10 igrača. A number or a word in the instrumental follows it
/// (ISSUES.md I-180).
fn is_preposition_s(t: Text, unit: &Next) -> bool {
    const ADVERBS: [&str; 7] = ["zatim", "potom", "pritom", "sasvim", "osim", "međutim", "posvem"];
    const TITLES: [&str; 5] = ["dr", "mr", "prof", "ing", "g"];
    let behind = t.next_word(unit.end);
    let word = latin(behind.word).to_lowercase();
    let word = word.as_str();
    latin(unit.word) == "s"
        && behind.begin > unit.end
        && (t.is_digit(behind.begin)
            || TITLES.contains(&word) && t.at(behind.end) == b'.'
            || word.len() > 2
                && !ADVERBS.contains(&word)
                && ["om", "em", "im", "ima", "ama", "šću", "ću"].iter().any(|tail| word.ends_with(tail)))
}

/// The months in the genitive, by their Croatian names ...
#[rustfmt::skip]
const MONTHS_CROATIAN: &[&str] = &[
    "siječnja", "veljače", "ožujka", "travnja", "svibnja", "lipnja", "srpnja", "kolovoza", "rujna",
    "listopada", "studenoga", "studenog", "prosinca",
    // (written without the signs: 5. sijecnja 2020.)
    "sijecnja", "veljace", "ozujka",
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

/// Whether a word is a month in any case: 29. decembar 2026., u srpnju 2024.
fn is_month(word: &str) -> bool {
    #[rustfmt::skip]
    const NOMINATIVES: &[&str] = &[
        "siječanj", "veljača", "ožujak", "travanj", "svibanj", "lipanj", "srpanj", "kolovoz", "rujan", "listopad",
        "studeni", "prosinac", "januar", "februar", "mart", "april", "maj", "jun", "juni", "jul", "juli", "avgust",
        "august", "septembar", "oktobar", "novembar", "decembar",
    ];
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "siječnj", "veljač", "ožujk", "travnj", "svibnj", "lipnj", "srpnj", "kolovoz", "rujn", "listopad", "studen",
        "prosinc", "januar", "februar", "mart", "april", "maj", "jun", "jul", "avgust", "august", "septembr", "oktobr",
        "novembr", "decembr",
    ];
    is_month_genitive(word)
        || NOMINATIVES.contains(&word)
        || word == "veljači"
        || STEMS.iter().any(|stem| word.strip_prefix(stem).is_some_and(|end| ["u", "om", "ome", "em"].contains(&end)))
}

/// The months as programs shorten them (CLDR): 5. ožu 2026. They stand for the genitive.
const SHORT_MONTHS: &[&str] =
    &["sij", "velj", "vel", "ožu", "tra", "svi", "lip", "srp", "kol", "ruj", "lis", "stu", "pro"];
/// The ending of the day before one of them: petog ožu.
const SHORT_MONTH_ENDING: &str = "og";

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
    "godišnjic", "obljetnic", "utakmic", "epizod", "emisij", "pobjed", "pobed", "beb",
    "objav", "milijard", "žlic", "kašik", "kašičic",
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

/// Whether a word in -om is the instrumental of a feminine noun: medaljom, šalicom,
/// rundom. Masculine nouns have -em behind a soft letter, but for mečom, padežom.
fn is_feminine_om(word: &str) -> bool {
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "ekipom", "klasom", "strankom", "skupinom", "grupom", "kamerom", "bocom", "terasom", "kartom", "loptom",
        "kockom", "jabukom", "kruškom", "olovkom", "greškom", "točkom", "tačkom", "kćerkom", "sestrom", "rukom",
        "nogom", "hranom", "bombom", "stranom", "zvijezdom", "zvezdom", "rundom", "dozom", "etapom", "razinom",
        "ulogom", "titulom", "lampom", "banknotom", "kopčom", "markom", "porukom", "tabletkom", "injekcijom",
        "tabletom", "kapsulom", "kunom", "pilulom", "ampulom",
        "mrežom",
        // (the commonest that are counted, hrLex and srLex 1.3; ISSUES.md I-174)
        "kolonom", "odlukom", "politikom", "pobjedom", "pobedom", "kontrolom", "pjesmom", "pesmom", "temom",
        "ženom", "cijenom", "cenom", "tvrtkom", "firmom", "metodom", "ponudom", "analizom", "polovinom", "promjenom",
        "promenom", "izmjenom", "izmenom", "zamjenom", "zamenom", "pojavom", "slikom", "izjavom", "crkvom", "vrstom",
        "količinom", "ocjenom", "ocenom", "oznakom", "molitvom", "presudom", "knjigom", "bankom", "izvedbom", "komandom",
        "predstavom", "djevojkom", "devojkom", "godinom", "stazom", "razlikom", "udrugom", "zastavom", "mjerom",
        "merom", "nagradom", "izložbom", "kaznom", "puškom", "uslugom", "zgradom", "odredbom", "krinkom", "vatrom",
        "žrtvom", "zvijezdom", "dvoranom", "tužbom", "bazom", "adresom", "scenom", "formom", "maskom", "platformom",
        "naznakom", "čokoladom", "prijavom", "licencom", "mašinom", "komorom", "kašikom", "uplatom", "isplatom",
        "lozinkom", "šifrom", "pogreškom", "ikonom", "kopijom", "sobom", "školom", "kućom", "ulicom",
        "datotekom", "mapom", "karticom", "stranicom", "tablicom", "tabelom", "minutom", "sekundom", "osobom",
        "iznimkom", "vrpcom", "trakom", "tipkom", "vezom", "žicom", "rutom", "epizodom", "sezonom", "cestom", "gumom",
        "granom", "glavom", "mamom", "bakom", "tetom", "kravom", "kozom", "ovcom", "mačkom", "pticom",
    ];
    const TAILS: [&str; 7] = ["jom", "ćom", "đom", "čom", "šom", "žom", "icom"];
    let masculine = word.ends_with("ežom") || word.ends_with("ečom");
    NOUNS.contains(&word) || !masculine && TAILS.iter().any(|tail| word.ends_with(tail))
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

/// The words after which a phrase in the nominative begins.
#[rustfmt::skip]
const BEFORE_SUBJECT: &[&str] = &[
    "je", "su", "bio", "bila", "bilo", "bili", "bit", "biti", "nije", "nisu", "i", "ili", "pa", "te", "a",
    "ali", "također", "takođe", "još", "kao", "to", "ta", "taj", "ovo", "ova", "ovaj", "samo", "zatim",
    "potom", "onda", "sada", "sad", "danas", "npr", "odnosno", "dakle", "naime", "već",
];

/// The parts of a period: krajem 19. stoljeća, početkom 1990. godina.
#[rustfmt::skip]
const PHASES: &[&str] = &[
    "krajem", "kraj", "kraja", "početkom", "početak", "početka", "sredinom", "sredina", "sredine", "sredinu",
    "koncem", "konac", "konca", "polovicom", "polovinom", "polovica", "polovina", "polovice", "polovine",
    "dio", "deo", "dijela", "dela", "dijelu", "delu", "kraju", "početku", "sredini", "potkraj",
];

/// Words that agree with a feminine noun behind the number: moja 3. godina, ova
/// 2. utrka.
#[rustfmt::skip]
const FEMININE_DETERMINERS: &[&str] = &[
    "nova", "ova", "moja", "tvoja", "svoja", "naša", "vaša", "njegova", "njihova", "koja", "čija", "svaka", "cijela",
    "cela", "čitava", "prošla", "protekla", "minula", "iduća", "sljedeća", "sledeća", "buduća", "tekuća", "zadnja",
    "posljednja", "poslednja", "prva", "druga", "treća", "ta", "njezina", "njena", "jedina", "završna", "današnja",
    "jučerašnja", "sutrašnja",
];

/// Whether the word before a number says that one year follows: nova 2011.
/// godina, će 2012. godina, školska 2023./2024. godina. Not all of them say it
/// before the decades 20. to 90. (Ikona 80. godina, izgrađena 70. godina).
fn before_one_year(prev: &str, is_year: bool) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "će", "bi", "da", "kako", "kad", "kada", "što", "šta", "jer", "ako", "li", "se", "gdje", "gde", "nego", "ni",
        "loša", "dobra", "bolja", "gora", "lošija", "teža", "duga", "vruća",
        "počela", "započela", "završila", "prošla", "došla", "stigla", "donijela", "donela", "nastupila", "počinje",
        "započinje", "završava", "prolazi", "dolazi", "stiže", "slijedi", "sledi",
    ];
    const NOUNS: [&str; 8] = ["scena", "hrana", "cijena", "cena", "žena", "zona", "istina", "većina"];
    prev.is_empty()
        || [BEFORE_SUBJECT, FEMININE_DETERMINERS].iter().any(|words| words.contains(&prev))
        || ["navršena", "jubilarna", "krizna", "puna"].contains(&prev)
        || is_year
            && (WORDS.contains(&prev)
                || prev.starts_with("naj") && prev.ends_with('a')
                || !NOUNS.contains(&prev) && ["ska", "čka", "ška", "na"].iter().any(|tail| prev.ends_with(tail)))
}

/// The ending of the ordinals `numbers` at `start` before "godina" behind them at
/// `after`, which is the nominative and the genitive plural. A year is the
/// nominative (Nova 2011. godina, školska 2023./2024. godina; ISSUES.md I-158) and
/// so is any year of a count (moja 3. godina). Decades are the plural: two together
/// (hitovi 1970. i 1980. godina), behind a part of a period or a preposition
/// (početkom 1990. godina, do 80. godina), and behind a noun (glazba 80. godina).
fn before_godina(t: Text, start: usize, after: usize, prev: &str, numbers: &[&str]) -> &'static str {
    let decades = numbers.iter().all(|number| number.ends_with('0') && *number != "10");
    let years = numbers.iter().all(|number| is_year(number));
    let several = numbers.len() > 1;
    // (studenti 3. i 4. godina studija)
    const PEOPLE: [&str; 9] =
        ["studenti", "studenat", "studente", "učeni", "polazni", "đac", "đak", "apsolven", "slušač"];
    if !years && PEOPLE.iter().any(|stem| prev.starts_with(stem)) {
        return "ih";
    }
    // '80. godina, 80. godina prošlog stoljeća
    let of_century = || {
        let which = t.next_word(t.next_word(after).end);
        let noun = t.next_word(which.end + usize::from(t.at(which.end) == b'.'));
        ["stoljeća", "stoleća", "vijeka", "veka"].contains(&latin(noun.word).as_str())
    };
    if decades && !years && (t.has_before(start, "'") || t.has_before(start, "\u{2019}") || of_century()) {
        return "ih";
    }
    let governed = PHASES.contains(&prev) || prev == "u" || WITH_GENITIVE.contains(&prev) || prev.ends_with("ih");
    let plural = if governed {
        decades || several || !years
    } else if several {
        // (2010. i 2020. godina bile su rekordne)
        decades && !(years && (prev.is_empty() || ["je", "su", "bile", "i"].contains(&prev)))
    } else {
        let value = small_value(numbers.first().copied().unwrap_or_default());
        decades && !before_one_year(prev, years) && (!years || (1920..=2000).contains(&value))
    };
    if plural { "ih" } else { "a" }
}

/// The ending of an ordinal before the nouns whose last letters are only like
/// those of a case: 1. problem, 2. razlog, 3. broj, 1. uloga, 2. programa
/// (ISSUES.md I-169). The commonest of hrLex and srLex 1.3 (CLARIN.SI, hdl
/// 11356/1232, 11356/1233), by the endings -og, -eg, -oj, -om, -em, -im, -ih, and
/// -oga, -ega, -ima, -ama.
fn own_ending(noun: &str) -> Option<&'static str> {
    #[rustfmt::skip]
    const MASCULINE: &[&str] = &[
        "razlog", "prijedlog", "predlog", "prilog", "bog", "blog", "nalog", "dijalog", "katalog", "monolog", "epilog",
        "prolog", "ulog", "zalog", "izlog", "polog", "talog", "vrtlog", "slog", "log", "rog", "stog", "smog",
        "pedagog", "snijeg", "sneg", "bijeg", "beg", "brijeg", "breg", "opseg", "doseg", "strateg", "bubreg", "uteg",
        "kovčeg", "biljeg", "stijeg",
        "broj", "razvoj", "odgoj", "uzgoj", "sloj", "spoj", "stroj", "ustroj", "preustroj", "boj", "dvoboj",
        "naboj", "proboj", "heroj", "zavoj", "zbroj", "zastoj", "konvoj", "kroj", "roj", "perivoj", "kauboj",
        "dom", "sindrom", "aerodrom", "hipodrom", "velodrom", "telekom", "slom", "lom", "prijelom", "prelom", "grom",
        "karcinom", "kondom", "simptom", "atom", "slalom", "veleslalom", "brodolom", "aksiom", "agronom", "astronom",
        "hematom", "fantom",
        "problem", "sistem", "prijem", "parfem", "modem", "tandem", "krem", "gem", "bedem", "teorem", "džem",
        "ekstrem", "amblem", "melem", "badem", "ekosistem", "podsistem", "harem", "totem",
        "tim", "režim", "obim", "kostim", "sinonim", "pseudonim", "enzim", "dim", "lim", "maksim",
        "stih", "tepih",
        // (the commonest of hrLex and srLex 1.3 that were missing; ISSUES.md I-280)
        "demagog", "oblog", "brlog", "nosorog", "jednorog", "buldog", "jastog", "beleg", "zbjeg", "prebjeg",
        "navoj", "prijevoj", "prevoj", "napoj", "bezbroj", "spokoj", "pokoj", "znoj", "škoj",
        "kamenolom", "ekonom", "melanom", "glaukom", "kromosom", "hromozom", "prolom", "idiom", "limfom", "sitcom",
        "showroom", "pogrom", "polinom", "autoslalom", "superveleslalom",
        "system", "angstrem", "bagrem", "rekvijem", "ekcem", "trijem", "endem", "šljem", "šlem", "kalem",
        "akronim", "toponim", "koenzim", "pobratim", "ćilim", "mejnstrim",
    ];
    #[rustfmt::skip]
    const FEMININE: &[&str] = &[
        "uloga", "podloga", "obloga", "droga", "sloga", "nesloga", "joga", "noga", "sinagoga", "šparoga", "omega",
        "pjega", "pega", "stega", "nega", "zaprega",
        "zima", "klima", "mikroklima", "rima", "plima", "maksima", "pantomima",
        "mama", "drama", "melodrama", "radiodrama", "monodrama", "reklama", "dama", "jama", "tama", "gama",
        "panorama", "marama", "pidžama", "salama", "galama", "zavrzlama",
    ];
    #[rustfmt::skip]
    const GENITIVES: &[&str] = &[
        "programa", "potprograma", "kilograma", "grama", "miligrama", "dekagrama", "mikrograma", "dijagrama",
        "telegrama", "autograma", "hrama", "srama", "islama", "tima", "režima", "obima", "dima", "lima", "enzima",
        "kostima", "sinonima", "pseudonima",
    ];
    let specialist = noun.ends_with("olog") && noun.len() > 5; // (teolog, kardiolog)
    // (kiloom, but s 1 radiom)
    #[rustfmt::skip]
    const PREFIXES: [&str; 20] = [
        "jota", "zeta", "eksa", "peta", "tera", "giga", "mega", "kilo", "hekto", "deka", "deci", "centi", "mili",
        "mikro", "nano", "piko", "femto", "ato", "zepto", "jokto",
    ];
    let ohm = noun.strip_suffix("om").is_some_and(|prefix| PREFIXES.contains(&prefix));
    if MASCULINE.contains(&noun) || specialist || ohm {
        Some("i")
    } else if FEMININE.contains(&noun) {
        Some("a")
    } else {
        GENITIVES.contains(&noun).then_some("og")
    }
}

/// The ending of the ordinal behind the name of a ruler or a pope (`rulers.rs`): Karlo 5.
/// bio je car, Elizabeta 2. umrla je.
fn ruler_ending(t: Text, start: usize, after: usize, number: &str) -> Option<&'static str> {
    #[rustfmt::skip]
    const BUSY: &[&str] = &[
        "ima", "nema", "nije", "ide", "neće", "će", "radi", "dolazi", "putuje", "mora", "može", "bi", "se", "i", "u",
        "na",
    ];
    const AT_HOME: [&str; 12] = [
        "slobodan", "slobodna", "zauzet", "zauzeta", "bolestan", "bolesna", "imao", "imala", "išao", "išla", "na",
        "doma",
    ];
    let prev = t.prev_word(start);
    let (name, capital) = latin_word(&prev.word);
    let value = small_value(number);
    if !(capital || prev.capital) || !(1..=30).contains(&value) {
        return None;
    }
    let (nominative, ending) = rulers::ruler(&name, "")?;
    // (Papa Ivan Pavao 2. dolazi, kralj Petar 1. ide)
    let (before, before_capital) = latin_word(&t.prev_word(prev.begin).word);
    let before_name = before_capital || t.prev_word(prev.begin).capital;
    let titled = rulers::title(&before.to_lowercase(), "").is_some()
        || before_name && rulers::ruler(&before, "").is_some_and(|(whole, _)| whole == before);
    if name == nominative && rulers::EVERYDAY.contains(&nominative) && !titled {
        let next = t.next_word(after);
        let word = latin(next.word);
        let busy = BUSY.contains(&word.as_str())
            || word == "je" && AT_HOME.contains(&latin(t.next_word(next.end).word).as_str());
        // (the pope Ivan 23.)
        if busy || value > 8 && value != 23 {
            return Some("og");
        }
    }
    // (Dao je Ivanu 2. jabuke: only the first two cases without a title)
    let plain = ["i", "a", "og", "e"].contains(&ending);
    (plain || titled).then_some(ending)
}

/// The ending of the ordinal `number` at `start` before the word `verb`: a rank
/// behind the verb to be and kao (Ona je 1. stigla, Hajduk kao 3. ulazi), the
/// number of a ruler (Ivan Pavao 2. dolazi), a day behind a preposition with the
/// genitive (Od 1. zatvara se cesta). Else "": a verb has no gender to agree with (7.
/// naglašava da; ISSUES.md I-157).
fn before_verb(t: Text, start: usize, after: usize, prev: &str, numbers: &[&str]) -> &'static str {
    const RANKED: [&str; 12] =
        ["je", "kao", "sam", "si", "nije", "uvijek", "uvek", "opet", "ponovno", "ponovo", "a", "svaka"];
    /// U nedjelju 12. održava se maraton, Dana 5. održava se sjednica
    #[rustfmt::skip]
    const BEFORE_DAY: &[&str] = &[
        "dana", "danas", "sutra", "jučer", "juče", "noći", "se", "ponedjeljak", "ponedeljak", "utorak", "srijedu",
        "sredu", "četvrtak", "petak", "subotu", "nedjelju", "nedelju", "subota", "nedjelja", "nedelja", "srijeda",
        "sreda",
    ];
    const MEN: [&str; 9] = ["Luka", "Nikola", "Ivica", "Jurica", "Saša", "Andrija", "Matija", "Ilija", "Mija"];
    let days = numbers.iter().all(|number| (1..=31).contains(&small_value(number)));
    let genitive = WITH_GENITIVE.contains(&prev) && !WITH_INSTRUMENTAL.contains(&prev);
    if days && (genitive || BEFORE_DAY.contains(&prev)) {
        return "og";
    }
    if numbers.len() > 1 {
        return "";
    }
    // Vodi Zubčić, 2. slijedi Kristoffersen; Kostelić 3. ulazi u cilj
    let before = t.prev_word(start);
    let mark = if prev.is_empty() { before.end } else { 0 };
    let behind_comma = mark > 1 && t.at(mark - 1) == b',' && t.is_letter(mark - 2);
    let surname = before.capital && prev.ends_with("ić");
    // (Jasna Pekić, 22. slaže se: the age)
    let rank = numbers.iter().all(|number| small_value(number) <= 12);
    if !(RANKED.contains(&prev) || rank && (behind_comma || surname)) {
        return "";
    }
    // Kao 2. nastupa Hrvatska
    let verb = t.next_word(after);
    let who = t.next_word(verb.end);
    let name = latin(who.word);
    let woman = prev == "kao" && !who.lowercase && name.ends_with('a') && !MEN.contains(&name.as_str());
    if woman || prev == "svaka" || latin(verb.word).ends_with("la") { "a" } else { "i" }
}

/// The ending of the ordinals `numbers` from `start` on, which share the word `next`
/// behind them at `after`: "" keeps the cardinal.
fn ordinal_ending(t: Text, start: usize, after: usize, numbers: &[&str], next: &str) -> &'static str {
    let prev = latin(&t.prev_word(start).word);
    let prev = prev.as_str();
    if is_month_genitive(next) {
        return "og"; // sedmog listopada
    }
    if SHORT_MONTHS.contains(&next) && t.is_before_year(t.next_word(after).end) {
        return SHORT_MONTH_ENDING; // 5. ožu 2026.
    }
    const RULED: [&str; 12] = [
        "umr",
        "bi",
        "posta",
        "vlada",
        "premin",
        "posjeti",
        "poseti",
        "rođen",
        "okrunjen",
        "naslijedi",
        "nasledi",
        "potpisa",
    ];
    let ends_phrase = NOT_COUNTED.contains(&next) || is_predicate(prev, next);
    if let [number] = numbers
        && (ends_phrase || RULED.iter().any(|stem| next.starts_with(stem)))
        && let Some(ending) = ruler_ending(t, start, after, number)
    {
        return ending;
    }
    // Svaki 5. traži posao, Svaki 3. je bolestan
    if prev == "svaki" && !next.is_empty() {
        return "i";
    }
    if ["min", "sek"].contains(&next) {
        return unit_ordinal_ending(prev, next);
    }
    // The noun shows its case itself: u ranom 19. stoljeću, katedrala 13. stoljeća
    if let Some(form) = ["stoljeć", "stoleć"].iter().find_map(|stem| next.strip_prefix(stem)) {
        return match form {
            "e" => "o",
            "u" => "om",
            "em" | "ima" => "im",
            _ => "og",
        };
    }
    // (u ranom 19. veku, pred 20. vekom)
    match ["vek", "vijek"].iter().find_map(|stem| next.strip_prefix(stem)) {
        Some("u") => return "om",
        Some("om" | "ovima") => return "im",
        _ => {}
    }
    // opekline 2. st., u 2. st. istog članka: the degree and the paragraph, whose
    // abbreviation is read as written
    if next == "st" {
        let abbreviation = t.next_word(after);
        let paragraph = t.is_digit(t.skip_spaces(abbreviation.end + 1));
        let degree = t.at(abbreviation.end) == b'.' && !paragraph && numbers.iter().all(|number| number.len() <= 2);
        return match governed_case(t, start, false) {
            _ if !degree => "",
            Case::Locative => "om",
            Case::Instrumental => "im",
            Case::Nominative if prev.is_empty() => "i",
            _ => "og",
        };
    }
    if MOTHER_AND_DAUGHTER.contains(&next) {
        return "a";
    }
    let locative = WITH_LOCATIVE.contains(&prev) || WITH_DATIVE.contains(&prev);
    // u svojoj tek 4. kolumni, u ovoj 1. priči: the word before the number shows the case
    let shown =
        if ["tek", "već"].contains(&prev) { t.prev_word(t.prev_word(start).begin) } else { t.prev_word(start) };
    let shown = latin(&shown.word);
    let shown = shown.as_str();
    let behind_oj = shown.ends_with("oj") && !["moj", "tvoj", "svoj"].contains(&shown) && own_ending(shown).is_none();
    // (na 1. cesti, u 2. karti: no infinitive follows a preposition)
    let infinitive = is_infinitive(next) && !(locative || behind_oj || is_adjective_i(next));
    if next.len() < 3 || NOT_COUNTED.contains(&next) || infinitive {
        return "";
    }
    if is_command(prev, next) {
        return "";
    }
    if ["do", "od"].contains(&prev) && is_command("", next) {
        return "og";
    }
    // (nastupa: also the genitive of nastup)
    if is_predicate(prev, next) || prev == "kao" && next == "nastupa" {
        return before_verb(t, start, after, prev, numbers);
    }
    if next == "godina" {
        return before_godina(t, start, after, prev, numbers);
    }
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));
    let genitive = WITH_GENITIVE.contains(&prev);
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    // (• 1. glava, → 2. noga: a sign is no word that governs)
    let sign = prev.chars().all(|c| !c.is_alphanumeric());
    let after_subject = sign || BEFORE_SUBJECT.contains(&prev) || FEMININE_DETERMINERS.contains(&prev);
    // 2. dana, bol 3. stupnja: no feminine noun, whatever stands before them
    if !(genitive || locative || instrumental) && ORDINAL_GENITIVE.contains(&next) {
        return "og";
    }
    // prvi vođa, od 2. kolege, s 3. sudijom
    if let Some(ending) = masculine_a_ending(next) {
        return match ending {
            "a" => "i",
            "i" => "om",
            "om" => "im",
            _ => "og",
        };
    }
    let feminine = feminine_ordinal_ending(next, genitive, instrumental);
    if !feminine.is_empty() {
        return feminine;
    }
    if let Some(ending) = own_ending(next) {
        return ending;
    }
    // Ronaldo se približava 1000. golu, uručili su je 100. posjetitelju
    #[rustfmt::skip]
    const DATIVES: &[&str] = &[
        "golu", "posjetitelju", "posetiocu", "korisniku", "kupcu", "gostu", "putniku", "pogotku", "članu", "igraču",
        "učeniku", "studentu", "polazniku", "pacijentu", "nastupu", "rođendanu",
    ];
    if DATIVES.contains(&next) {
        return "om";
    }
    // The endings that show the case by themselves: u devedesetim godinama
    const BY_ENDING: [(&[&str], &str); 4] =
        [(&["og", "eg", "oga", "ega"], "og"), (&["im", "ima", "ama"], "im"), (&["ih"], "ih"), (&["oj", "ioj"], "oj")];
    if let Some(&(_, ending)) = BY_ENDING.iter().find(|(tails, _)| ends(tails)) {
        return ending;
    }
    // s 1. kombinacijom, pred 2. rundom; s 1. brzinom
    // (zapovijeda 2. bojnom, 204. brigadom: with no preposition too; not s njegovim 1. romanom)
    let feminine = |stem| is_feminine_in_u(&format!("{stem}u"));
    let of_another =
        shown.ends_with("im") || !instrumental && (locative || ["om", "em"].iter().any(|tail| shown.ends_with(tail)));
    if is_feminine_om(next) || !of_another && next.strip_suffix("om").is_some_and(feminine) {
        return "Om";
    }
    let either = |yes: bool, a: &'static str, b: &'static str| if yes { a } else { b };
    // The case as the word before the number shows it: svoju prvu pripovijest, njegovom petom
    // djetetu. Until 2026-12-29 the noun's last letter alone decided, whatever its gender: Počinje
    // prvog faza, na prvom stranu, u svojoj prvi sjednici (ISSUES.md I-278). Of the 565 ordinals
    // that the treebanks of Croatian and Serbian have in words 552 are read as they are written
    // there, 505 before
    let shows = |tails: &[&str]| shown.len() > 2 && tails.iter().any(|tail| shown.ends_with(tail));
    // na 1. velikom ispitu, svojom 1. samostalnom izložbom; proglašen je 1. igračem
    if ends(&["om", "em"]) {
        let behind = t.next_word(t.next_word(after).end);
        let noun = latin(behind.word);
        // (not s 2. isparivačem količinu, s 3. mjestom tijekom)
        let agrees = noun.len() > 2
            && !NOT_COUNTED.contains(&noun.as_str())
            && (["om", "em"].iter().any(|tail| noun.ends_with(tail)) || !instrumental && noun.ends_with('u'));
        return either(locative || shows(&["om", "em"]) || behind.lowercase && agrees, "om", "im");
    }
    let onto = ["u", "na", "po"].contains(&prev);
    // (krajem 2011. i prvog kvartala 2012., u 2023. i prvom tromjesečju 2024.)
    let joined = ["i", "ili", "te"].contains(&prev);
    let accusative = || {
        ["za", "na", "u", "kroz", "uz", "niz"].contains(&prev)
            || shows(&["u"])
            || object_before(t, start) == Object::Counted
    };
    // (zastupnici 9. saziva, rak 4. stadija: also the nouns that is_feminine_in_u() knows, but for those
    // that a feminine one is spelled like)
    let of_feminine = (next.strip_suffix('a').is_some_and(|stem| is_feminine_in_u(&format!("{stem}u")))
        || ["studija", "premijera", "domena", "tona"].contains(&next))
        && next != "rata"
        && !AMBIGUOUS_IN_A.contains(&next);
    let ending = match last_digit(next) {
        // do trećeg razreda
        // (svog 2. bataljuna, mog 5. posjeta)
        b'a' if genitive || shows(&["og", "eg"]) && own_ending(shown).is_none() => "og",
        // (20. sječnja 2018., 15. oktobara 2014.: a month with a slip of the pen)
        b'a' if numbers.iter().all(|number| (1..=31).contains(&small_value(number)))
            && ends(&["bra", "nja", "ara"])
            && t.is_before_year(t.next_word(after).end) =>
        {
            "og"
        }
        // za prva mjesta; za prvog trenera
        // (preimenovana u 9. gardijska brigada: a name in the nominative)
        b'a' if locative || instrumental => either(is_neuter_a(next) || of_feminine, "a", "og"),
        // • prva nagrada
        b'a' if after_subject && !joined => either(MASCULINE_GENITIVE.contains(&next) && next != "unuka", "og", "a"),
        // Počinje prva faza; odlomak trećeg članka, poslije drugog svj. rata
        b'a' => either(of_feminine, "a", "og"),
        // prvi rezime; prvo dijete; druge godine
        b'e' if MASCULINE_E.contains(&next) => "i",
        b'e' => either(!genitive && is_neuter_e(next), "o", "e"),
        // prvo mjesto; prvi auto, prvi dio
        b'o' if !is_feminine_i(next) => either(is_masculine_o(next), "i", "o"),
        // prvi intervju; s prvom riječju; na prvu stranu, na prvom mjestu, na prvom listu
        b'u' if MASCULINE_U.contains(&next) => "i",
        b'u' if ["s", "sa"].contains(&prev) || instrumental && next.ends_with("šću") && next != "gošću" => "Om",
        b'u' if onto => either(is_feminine_in_u(next) && next != "listu", "u", "om"),
        b'u' if locative => "om",
        // njegovom petom djetetu, namijenjeno osmom izdanju; prvu nagradu
        b'u' => {
            // (za 2. najmanju ligu)
            let verbal = ends(&["anju", "enju", "stvu", "štvu"]) && !next.ends_with("manju");
            let dative = joined || shows(&["om", "em"]) || verbal;
            either(is_dative_in_u(next) || dative && !is_feminine_in_u(next), "om", "u")
        }
        // u prvoj noći; druge riječi
        b'i' if is_feminine_i(next) || next == "dobi" => either(locative || instrumental || behind_oj, "oj", "e"),
        // ušli su u drugi svjetski rat, na prvi jutarnji vlak
        b'i' if is_adjective_i(next) => "i",
        // u prvoj godini, pripada prvoj generaciji; prvi koraci
        b'i' => either(locative || behind_oj || is_dative_iji(next), "oj", "i"),
        // za prvu pomoć; prva stvar, prva misao; treći članak
        _ if is_feminine_i(next) => either(accusative(), "u", "a"),
        _ => "i",
    };
    // Od 1. do 10. važi popust, do 15. traju prijave: no such ending is a genitive's,
    // so these are days
    const FROM: [&str; 11] =
        ["od", "do", "nakon", "poslije", "posle", "prije", "pre", "između", "izmedju", "oko", "iza"];
    let days = FROM.contains(&prev) && numbers.iter().all(|number| (1..=31).contains(&small_value(number)));
    if days && ["i", "u", "o"].contains(&ending) { "og" } else { ending }
}

/// Whether a word in -i is an adjective of a masculine noun and not the dative of a feminine
/// one (u 1. točki): u 2. svjetski rat, na 1. politički skup (ISSUES.md I-220), na 1. jutarnji
/// vlak, u 2. glavni dio (I-278).
fn is_adjective_i(word: &str) -> bool {
    #[rustfmt::skip]
    const COMMON: &[&str] = &[
        "novi", "stari", "veliki", "mali", "veći", "manji", "najveći", "najmanji", "bolji", "najbolji", "sljedeći",
        "sledeći", "idući", "zadnji", "posljednji", "poslednji", "srednji", "pravi", "dobri", "žuti", "crveni",
        "zlatni", "zeleni", "plavi", "crni", "bijeli", "beli", "cijeli", "celi", "cjeloviti",
    ];
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "puški", "freski", "maski", "daski", "kocki", "kazni", "himni", "blagajni", "ljekarni", "vojarni", "kasarni",
        "kolumni", "tajni", "srni", "jakni", "lajni", "cisterni", "greški", "pogreški", "usni", "slastičarni",
        "taverni", "basni", "lanterni", "akni", "zlatarni", "vojski", "urni", "njuški", "visoravni", "zaravni",
        "bojazni", "rerni", "bojni", "sestrični", "krafni", "krofni", "kolajni", "plijesni", "plesni", "pekarni",
        "opni", "cvjećarni", "kragni", "ujni", "kraljevni", "pjesni", "pesni", "sablazni", "voćarni", "mašni", "kaverni",
        "autocisterni", "rolni", "vekni", "roletni", "kruški", "guski", "groteski", "ljuski", "podrški", "kriški",
        "bilješki", "beleški", "zabilješki", "zabeleški", "opaski", "drški", "kokoški", "čaški", "liski", "arabeski",
    ];
    let mut letters = word.chars().rev();
    let consonant = letters.nth(2).is_some_and(|c| !"aeiou".contains(c)) && word.ends_with("ni");
    let tail = ["ski", "ški", "ički", "rnji"].iter().any(|tail| word.ends_with(tail));
    COMMON.contains(&word) || MASCULINE_I.contains(&word) || (consonant || tail) && !NOUNS.contains(&word)
}

/// Whether a word in -iji is the dative of a noun and no comparative: pripada 1. generaciji,
/// not 1. stariji brat.
fn is_dative_iji(word: &str) -> bool {
    ["ciji", "siji", "ziji", "giji", "oriji"].iter().any(|tail| word.ends_with(tail)) && word.len() > 6
}

/// Whether a word in -a is of a neuter noun: mjesta, pitanja, prvenstva.
fn is_neuter_a(word: &str) -> bool {
    NEUTER_GENITIVE.contains(&word) || ["nja", "stva", "štva", "šta", "đa"].iter().any(|tail| word.ends_with(tail))
}

/// Whether a word is stoljeće or vijek in one of its forms.
fn is_century_noun(word: &str) -> bool {
    const ENDINGS: [&str; 9] = ["", "a", "u", "e", "om", "ova", "ovi", "ove", "ovima"];
    let century = ["vek", "vijek"].iter().find_map(|stem| word.strip_prefix(stem));
    word.starts_with("stoljeć") || word.starts_with("stoleć") || century.is_some_and(|end| ENDINGS.contains(&end))
}

/// The centuries in Roman numerals: u XIX. stoljeću, XX век.
const CENTURIES: Centuries = Centuries {
    is_noun: is_century_noun,
    abbreviations: &["st", "stolj"],
    joining: &["i", "ili", "te", "do", "odnosno", "a", "pa"],
    passage: [&["iz", "s", "sa", "od"], &["u", "na"]],
    without_period: true,
};

/// The words that begin a sentence before VI the pronoun and IV intravenous, and name nothing
/// that is numbered: Kako VI, Terapija IV (ISSUES.md I-224, I-228).
#[rustfmt::skip]
const NO_NAMES: &[&str] = &[
    "kako", "kad", "kada", "ako", "dok", "jer", "da", "što", "šta", "sta", "zašto", "zasto", "gdje", "gde",
    "kamo", "kuda", "tko", "ko", "koga", "koji", "koliko", "i", "a", "ali", "no", "nego", "ni", "niti", "pa",
    "te", "ili", "samo", "baš", "sad", "sada", "danas", "sutra", "jučer", "juče", "onda", "tada", "tako", "evo",
    "eto", "zar", "možda", "naravno", "molim", "molimo", "dakle", "ipak", "čak", "ovdje", "ovde", "tu", "to",
    "ste", "hvala", "neka", "budući", "zato", "zbog", "osim", "poput", "kao", "terapija", "infuzija",
    "injekcija", "primjena", "primena", "lijek", "lek", "antibiotik", "doza", "kanila", "otopina", "rastvor",
    "davanje", "pristup",
];

/// The other Roman numerals: II. svjetski rat, Ivan Pavao II., Glava III., Rocky II.
const ROMANS: Romans = Romans {
    joining: &["i", "ili", "te", "do", "odnosno"],
    ordinal_without_period: true,
    is_part: |word| {
        const STEMS: [&str; 9] =
            ["poglavlj", "potpoglavlj", "odjelj", "odelj", "stupnj", "svesk", "aneks", "kategorij", "stadij"];
        const FORMS: [&str; 19] = [
            "glava", "glave", "glavi", "glavu", "glavom", "knjiga", "knjige", "knjizi", "knjigu", "tom", "toma",
            "svezak", "stupanj", "stepen", "stepena", "tip", "tipa", "faza", "faze",
        ];
        label(word).is_some() || FORMS.contains(&word) || STEMS.iter().any(|stem| word.starts_with(stem))
    },
    is_named: |word| {
        // (a car is often written small: golf IV)
        const MORE: [&str; 16] = [
            "tipa", "tipu", "tipom", "faze", "fazu", "grupe", "grupu", "skupine", "golf", "golfa", "golfu", "golfom",
            "clio", "clia", "cliu", "cliom",
        ];
        label(word).is_some()
            || [LABELS, NUMBERED_NAMES, &DECIMAL_LABEL_FORMS, &MORE].iter().any(|words| words.contains(&word))
            || DECIMAL_LABELS.iter().any(|stem| word.starts_with(stem))
    },
    governs: |word| {
        [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL, &["kroz", "niz", "uz", "i", "a"]]
            .iter()
            .any(|words| words.contains(&word))
    },
    numbered: &[
        "gimnazij",
        "razred",
        "osnovn",
        "brigad",
        "gardijsk",
        "hrvatsk",
        "srpsk",
        "bosansk",
        "lig",
        "mirovinsk",
        "svjetsk",
        "svetsk",
        "kongres",
        "sabor",
        "stupanj",
        "stupnj",
        "stepen",
        "klas",
        "kategorij",
        "faz",
        "divizij",
        "bataljun",
        "bataljon",
        "korpus",
        "križarsk",
        "sjednic",
        "sednic",
        "saziv",
        "policijsk",
        "simfonij",
        "međunarodn",
    ],
    word: "I",
    headings: &[
        "glava",
        "poglavlje",
        "potpoglavlje",
        "odjeljak",
        "odeljak",
        "pododjeljak",
        "pododeljak",
        "članak",
        "član",
        "stavak",
        "stav",
        "točka",
        "tačka",
        "prilog",
        "aneks",
        "dodatak",
        "amandman",
    ],
    persons: &["tom", "toma"],
    is_ranked: |word| {
        const STEMS: [&str; 27] = [
            "kvartal",
            "tromjeseč",
            "tromeseč",
            "polugodišt",
            "polugodišnj",
            "semest",
            "dinastij",
            "armij",
            "generacij",
            "proletersk",
            "krajišk",
            "olimpij",
            "zasjedanj",
            "zasedanj",
            "izdanj",
            "konferencij",
            "festival",
            "turnir",
            "ciklus",
            "stadij",
            "poglavlj",
            "odjeljenj",
            "odeljenj",
            "koncil",
            "internacional",
            "udarn",
            "zon",
        ];
        const FORMS: [&str; 26] = [
            "godina", "godine", "godini", "godinu", "kolo", "kola", "kolu", "mjesto", "mjesta", "mjestu", "mesto",
            "mesta", "mestu", "grupa", "grupe", "grupi", "grupu", "skupina", "skupine", "skupini", "skupinu", "odjel",
            "odjela", "odjelu", "sprat", "red",
        ];
        FORMS.contains(&word) || STEMS.iter().any(|stem| word.starts_with(stem)) || is_century_noun(word)
    },
    no_names: NO_NAMES,
    capital_adjectives: &["svjetsk", "svetsk", "vatikansk", "lateransk", "balkansk", "punsk", "srpsk", "križarsk"],
    ruler: rulers::ruler,
    title: rulers::title,
    everyday: rulers::EVERYDAY,
    byname: rulers::byname,
    is_royal: rulers::is_royal,
    is_century: is_century_noun,
    years: &["godine", "godini", "godinu", "godina", "god"],
    dynasties: rulers::DYNASTIES,
    written_endings: &[
        "i", "a", "o", "og", "oga", "om", "ome", "im", "ih", "e", "u", "oj", "ti", "ta", "to", "tog", "toj",
    ],
    ordinal,
};

/// The words of the academic titles.
const TITLES: written_out::Titles = written_out::Titles {
    science: "znanosti",
    woman_doctor: "doktoric",
    economist: "ekonomist",
    woman_economist: "ekonomistica",
    woman_professor: "profesoric",
    woman_docent: "docentic",
    associate: "izvanredn",
    full: "redovit",
    example: "na primjer",
    page: "stranic",
};

/// The text with the abbreviation of a century written out in the case of its ordinal: iz
/// 18. st. u Splitu is iz 18. stoljeća u Splitu, u 20. st. is u 20. stoljeću (the
/// maintainer's answer of 2026-12-28; ISSUES.md I-215). So the rules that read a century
/// by its noun read this one too: krajem 19. i početkom 20. st. The
/// others that are written out are in `written_out.rs`.
///
/// Its period is silent, but where the sentence ends with it: before a capital, at the
/// end of a line. Not the paragraph of a law (čl. 5. st. 2., čl. 5. st.) nor the degree of
/// a burn (opekline 2. st.).
fn write_out_centuries(text: &str) -> Cow<'_, str> {
    let t = Text::new(text);
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    while i < t.len() {
        if !t.is_digit(i) {
            i += 1;
            continue;
        }
        let start = i;
        i = t.digits_end(start);
        if i - start > 2 || t.at(i) != b'.' || t.is_written_on(start) {
            continue;
        }
        let abbreviation = t.next_word(i + 1);
        let end = abbreviation.end;
        let word = latin(abbreviation.word);
        if !abbreviation.lowercase || !["st", "stolj"].contains(&word.as_str()) || t.at(end) != b'.' {
            continue;
        }
        let behind = t.skip_spaces(end + 1);
        if t.is_digit(behind) || is_no_century(t, start) {
            continue;
        }
        let ending = match century_case(t, start) {
            Case::Nominative | Case::Accusative => "e",
            Case::Genitive => "a",
            Case::Locative => "u",
            Case::Instrumental => "em",
        };
        out.push_str(t.str(copied, abbreviation.begin));
        if abbreviation.begin == i + 1 {
            out.push(' '); // u 19.st.
        }
        out.push_str("stoljeć");
        out.push_str(ending);
        let goes_on = t.lowercase_at(behind)
            || matches!(t.at(end + 1), b',' | b';' | b':' | b'!' | b'?' | b')' | b']' | b'/')
            || matches!(t.at(behind), b'(' | b'-')
            || t.has(behind, "\u{2013}");
        copied = if goes_on { end + 1 } else { end };
        if goes_on && behind == end + 1 && t.lowercase_at(behind) {
            out.push(' ');
        }
        i = end;
    }
    if copied == 0 {
        return Cow::Borrowed(text);
    }
    out.push_str(t.str(copied, t.len()));
    Cow::Owned(out)
}

/// The case of a century whose number stands at `start`: that of the words before the
/// first of its numbers (između 15. i 18. st.), and the accusative of one that time goes
/// to (na prijelazu iz 19. u 20. st.).
fn century_case(t: Text, start: usize) -> Case {
    // The number of an ordinal whose period ends at `end`
    let ordinal_before = |end: usize| {
        let period = end.checked_sub(1).filter(|&at| t.at(at) == b'.')?;
        let digits = (0..period).rev().take_while(|&at| t.is_digit(at)).count();
        (1..=2).contains(&digits).then(|| period - digits)
    };
    let mut first = start;
    loop {
        let word = t.prev_word(first);
        let joint = if ["i", "ili", "te", "odnosno"].contains(&latin(&word.word).as_str()) {
            word.ahead
        } else {
            let mark = t.blanks_begin(first);
            let dash = if t.str(0, mark).ends_with('\u{2013}') { 3 } else { 1 };
            if !(dash == 3 || mark > 0 && matches!(t.at(mark - 1), b'-' | b'/' | b',')) {
                break;
            }
            t.blanks_begin(mark - dash)
        };
        // (između 15. st. i 18. st.)
        let abbreviation = t.prev_word(joint.saturating_sub(1));
        let written = ["st", "stolj"].contains(&latin(&abbreviation.word).as_str());
        let Some(earlier) = ordinal_before(if written { abbreviation.ahead } else { joint }) else { break };
        first = earlier;
    }
    let before = t.prev_word(first);
    let word = latin(&before.word);
    let word = word.as_str();
    // 2. pol. 19. st., poč. 20. st.
    if word.is_empty() && before.end > 0 && t.at(before.end - 1) == b'.' {
        let part = latin(&t.prev_word(before.end - 1).word);
        if ["pol", "polov", "poč", "sred", "čet", "četv"].contains(&part.as_str()) {
            return Case::Genitive;
        }
    }
    if ["u", "na"].contains(&word) && !before.capital {
        let from = latin(&t.prev_word(before.ahead).word);
        if ordinal_before(before.ahead).is_some() || from.starts_with("stolj") || from.starts_with("stoleć") {
            return Case::Accusative;
        }
    }
    match governed_case(t, first, false) {
        // (kroz cijelo 19. st.)
        _ if ["cijelo", "celo", "čitavo", "svako", "ono", "ovo", "prošlo"].contains(&word) => Case::Nominative,
        // What does not agree with a neuter noun is no word before it that it is the
        // subject or the object of: katedrala 13. st., sagrađena 13. st.
        Case::Nominative | Case::Accusative
            if word.len() > 3
                && ["la", "na", "ta", "en", "an", "ao", "io", "ke"].iter().any(|end| word.ends_with(end)) =>
        {
            Case::Genitive
        }
        case => case,
    }
}

/// Whether st. behind the number at `start` is no century: the paragraph of an article
/// (čl. 5. st., članka 5. i 6. st.), the degree of a burn or an illness.
fn is_no_century(t: Text, start: usize) -> bool {
    #[rustfmt::skip]
    const DEGREES: [&str; 12] = [
        "opek", "ozebl", "ozljed", "povred", "uganuć", "hipertenz", "hemoroid", "herni", "proširen", "gušavost", "invalid",
        "insuficijen",
    ];
    // The article behind its paragraph: u 1. st. čl. 14., u 2. st. istog članka
    let of = t.next_word(t.next_word(t.digits_end(start) + 1).end + 1);
    let of = if ["istog", "tog", "ovog", "navedenog", "istoga", "toga", "ovoga"].contains(&latin(of.word).as_str()) {
        t.next_word(of.end)
    } else {
        of
    };
    let of = latin(of.word);
    if ABBREVIATED.contains(&of.as_str()) || label(&of).is_some() {
        return true;
    }
    let mut pos = start;
    // (past the other numbers: čl. 5. i 6. st., čl. 25. u 3. st.)
    for _ in 0..6 {
        let before = t.prev_word(pos);
        if before.word.is_empty() {
            // The period of an abbreviation or of an ordinal, a comma
            let mark = t.blanks_begin(pos);
            if mark == 0 || !matches!(t.at(mark - 1), b'.' | b',') {
                return false;
            }
            pos = mark - 1;
            continue;
        }
        let word = latin(&before.word);
        // (and past another century: između 15. st. i 18. st.)
        let century = before.ahead > 0 && t.at(before.ahead - 1) == b'.' && ["st", "stolj"].contains(&word.as_str());
        if !(century || t.is_digit(before.begin) || ["i", "ili", "te", "do", "u"].contains(&word.as_str())) {
            return ABBREVIATED.contains(&word.as_str())
                || label(&word).is_some()
                || DEGREES.iter().any(|stem| word.starts_with(stem));
        }
        pos = before.begin;
    }
    false
}

/// The masculine nouns that stand in the genitive behind an ordinal at the head
/// of a phrase, where another word in -a is a feminine noun (2. nagrada;
/// ISSUES.md I-154).
#[rustfmt::skip]
const ORDINAL_GENITIVE: &[&str] = &[
    "dana", "stupnja", "stepena", "razreda", "sata", "mjeseca", "meseca", "tjedna", "vijeka", "veka", "članka",
    "člana", "kata", "sprata", "ciklusa", "puta", "gola", "gosta", "kupca", "korisnika", "putnika", "posjetitelja",
    "posetioca", "primjerka", "primerka", "nastupa", "rođendana", "jubileja", "koncerta", "kilometra", "pratitelja", "pratioca",
    "pretplatnika", "pacijenta", "donatora", "polaznika", "studenta", "učenika",
];

/// The parts of a law or a contract, in every form, with the ending of an
/// ordinal behind them (stavak prvi, točke treće; stavci prvi, drugi i treći, each
/// of them one).
fn label(word: &str) -> Option<&'static str> {
    // (the nominative, the genitive, the dative and locative, the instrumental)
    const IN_AK: &[(&str, &str)] = &[
        ("ak", "i"),
        ("ka", "og"),
        ("ku", "om"),
        ("kom", "im"),
        ("ci", "i"),
        ("aka", "og"),
        ("cima", "im"),
        ("ke", "i"),
        ("kama", "Om"),
    ];
    const MASCULINE: &[(&str, &str)] = &[
        ("", "i"),
        ("a", "og"),
        ("u", "om"),
        ("om", "im"),
        ("ovi", "i"),
        ("ova", "og"),
        ("ovima", "im"),
        ("ove", "i"),
        ("i", "i"),
        ("ima", "im"),
        ("e", "i"),
    ];
    const FEMININE: &[(&str, &str)] = &[("a", "a"), ("e", "e"), ("i", "oj"), ("u", "u"), ("om", "Om"), ("ama", "Om")];
    const NEUTER: &[(&str, &str)] = &[("e", "o"), ("a", "og"), ("u", "om"), ("em", "im"), ("ima", "im")];
    type Forms = (&'static [&'static str], &'static [(&'static str, &'static str)]);
    const LABELS: [Forms; 8] = [
        (&["član", "stav", "odlom", "odjelj", "odelj", "dodat"], IN_AK),
        (&["paragraf", "amandman", "član", "prilog", "aneks"], MASCULINE),
        // (not stavi and stave, the verb: Stavi 2. koru u tepsiju)
        (&["stav"], MASCULINE.split_at(8).0),
        (&["priloz"], &[("i", "i"), ("ima", "im"), ("e", "i")]),
        (&["doda"], &[("ci", "i"), ("cima", "im")]),
        (&["točk", "tačk", "alinej", "glav"], FEMININE),
        (&["točak", "tačak"], &[("a", "e")]),
        (&["poglavlj"], NEUTER),
    ];
    let word = ["pod", "pot"].iter().find_map(|prefix| word.strip_prefix(prefix)).unwrap_or(word);
    LABELS.iter().find_map(|&(stems, endings)| {
        let rest = stems
            .iter()
            .find_map(|stem| word.strip_prefix(stem).filter(|rest| endings.iter().any(|e| e.0 == *rest)))?;
        endings.iter().find(|(tail, _)| *tail == rest).map(|&(_, ending)| ending)
    })
}

/// Whether a label is one of the feminine ones: točka, alineja, glava.
fn is_feminine_label(word: &str) -> bool {
    ["toč", "tač", "podtoč", "podtač", "alinej", "glav"].iter().any(|stem| word.starts_with(stem))
}

/// The label of a number ([`numbered_label`]).
struct Label {
    /// Its word, in small letters, with its place
    word: String,
    raw: Prev,
    /// Other numbers stand between the two, so the label is in the plural
    across: bool,
    /// The range begins with a preposition: točke od 1. do 5.
    from: bool,
    /// čl., st., tač.
    abbreviated: bool,
}

/// The case of a label, which an abbreviation does not show.
#[derive(Clone, Copy)]
enum Case {
    Nominative,
    Genitive,
    Accusative,
    Locative,
    Instrumental,
}

impl Case {
    /// The case that the ending of an ordinal behind a label shows.
    fn of(ending: &str) -> Case {
        match ending {
            "og" | "e" => Case::Genitive,
            "u" => Case::Accusative,
            "om" | "oj" => Case::Locative,
            "im" | "Om" => Case::Instrumental,
            _ => Case::Nominative,
        }
    }

    /// The ending of an ordinal behind članak and stavak or behind točka.
    fn ending(self, feminine: bool) -> &'static str {
        let (masculine, feminine_one) = match self {
            Case::Nominative => ("i", "a"),
            Case::Genitive => ("og", "e"),
            Case::Accusative => ("i", "u"),
            Case::Locative => ("om", "oj"),
            Case::Instrumental => ("im", "Om"),
        };
        if feminine { feminine_one } else { masculine }
    }
}

/// The abbreviated labels of a law; "t." is one only behind another.
const ABBREVIATED: [&str; 5] = ["čl", "st", "tač", "toč", "tbr"];

/// What is a law, in front of or behind its article: KZ, ZPP, ZOO, UFEU.
fn is_short_law(word: &str) -> bool {
    const NAMES: [&str; 12] = ["KZ", "OZ", "UZP", "GDPR", "OUZP", "UFEU", "UEU", "EKLJP", "KZH", "KZS", "KZRH", "SPUO"];
    let capitals = word.chars().all(char::is_uppercase);
    let name = latin(word).to_uppercase();
    capitals && (NAMES.contains(&name.as_str()) || (2..6).contains(&name.chars().count()) && name.starts_with('Z'))
}

/// The word before `pos` in the same sentence, past blanks and marks, in small Latin
/// letters. A sentence ends behind a word that is no abbreviation, and behind a number
/// where what follows is not the name of a law: u čl. 5. Međutim, čl. 6.
fn word_back(t: Text, pos: usize) -> Option<(String, Prev)> {
    let mut end = pos;
    while end > 0 && !t.is_word(end - 1) {
        let mark = t.at(end - 1);
        let before = t.prev_word(end - 1);
        if mark == b'.' && before.end == end - 1 && !before.word.is_empty() {
            let next = t.next_word(end);
            let capital = next.word.chars().next().is_some_and(char::is_uppercase);
            let short = before.word.chars().count() < 4 && !is_short_law(t.str(before.begin, before.end));
            let ends = if t.is_digit(end - 2) { !law_follows(t, t.digits_begin(end - 1), end) } else { !short };
            if capital && ends {
                return None;
            }
        }
        if matches!(mark, b'\n' | b'!' | b'?') {
            return None;
        }
        end -= 1;
    }
    let word = t.prev_word(end);
    (!word.word.is_empty()).then(|| (latin(&word.word).to_lowercase(), word))
}

/// How far down in a law a label stands: an article, its paragraph, a point of that.
fn depth(label: &str) -> u8 {
    match label.strip_prefix("pod").or_else(|| label.strip_prefix("pot")).unwrap_or(label) {
        "t" => 2,
        "st" => 1,
        word if ["toč", "tač", "alinej"].iter().any(|stem| word.starts_with(stem)) => 2,
        word if word.starts_with("stav") => 1,
        _ => 0,
    }
}

/// A label that stands with its number before another one: its word in small letters,
/// where it begins, and whether it is abbreviated.
struct Cited {
    word: String,
    begin: usize,
    abbreviated: bool,
}

/// The label whose numbers end before `begin`: članka 5., st. 2., čl. 5.a st. 2., toč. a)
/// i b) st. 2., čl. V. st. 1., Članak 10. – st. 2.
fn citation_before(t: Text, begin: usize) -> Option<Cited> {
    let (mut pos, mut counted) = (begin, false);
    for _ in 0..24 {
        let mut end = t.blanks_begin(pos);
        if let Some(mark) = [",", "/", "-", "–", "—"].iter().find(|mark| t.has_before(end, mark)) {
            pos = end - mark.len();
            continue;
        }
        let bracket = t.has_before(end, ")");
        let dotted = t.has_before(end, ".");
        end -= usize::from(bracket || dotted);
        let mut from = end;
        while from > 0 && t.is_word(from - 1) && !["–", "—"].iter().any(|dash| t.has_before(from, dash)) {
            from -= 1;
        }
        let written = t.str(from, end);
        let word = latin(written).to_lowercase();
        if counted && dotted && (ABBREVIATED.contains(&word.as_str()) || word == "t") {
            return Some(Cited { word, begin: from, abbreviated: true });
        }
        let plain = !bracket && !dotted;
        if counted && plain && label(&word).is_some() {
            return Some(Cited { word, begin: from, abbreviated: false });
        }
        pos = from;
        // (članaka od 9. do 12. i čl. 15.)
        if plain && (JOINING.contains(&word.as_str()) || counted && word == "od") {
            continue;
        }
        let digits = written.bytes().take_while(u8::is_ascii_digit).count();
        let letters = written[digits..].chars().count();
        let number = (1..5).contains(&digits) && letters <= 1;
        // (čl. 11.a, st. 2.)
        let written_on = t.has_before(from, ".") && t.is_digit(from.wrapping_sub(2));
        let preposition = plain && !written_on && ["u", "o", "s", "k", "a"].contains(&word.as_str());
        let letter = digits == 0 && letters == 1 && !preposition;
        let numerals: &[u8] = if bracket { b"IVXLCivx" } else { b"IVXLC" };
        // (čl. VI st. 3.)
        let roman = letters > usize::from(plain) && written.bytes().all(|b| numerals.contains(&b));
        if !(number || letter || roman) {
            return None;
        }
        counted = true;
        pos -= usize::from(bracket && t.has_before(from, "("));
    }
    None
}

/// The label nearest before `begin` in the same sentence that stands as high in a law as
/// one at `depth_of`, past the names of laws: Na temelju čl. 35. Zakona o radu (NN 33/01,
/// 60/01) i čl. 20. Statuta. Else the nearest one of all.
fn cited_before(t: Text, begin: usize, depth_of: u8) -> Option<Cited> {
    let (mut pos, mut other) = (begin, None);
    for _ in 0..60 {
        let Some((name, word)) = word_back(t, pos) else {
            break;
        };
        pos = word.begin;
        let abbreviated = t.at(word.end) == b'.' && ABBREVIATED.contains(&name.as_str());
        let next = t.skip_spaces(word.end + usize::from(abbreviated));
        let numbered = t.is_digit(next) || t.at(next) == b'(' || t.at(next + 1) == b')' || t.at(next + 1) == b'.';
        if numbered && (abbreviated || label(&name).is_some()) {
            let found = Cited { word: name, begin: word.begin, abbreviated };
            if depth(&found.word) == depth_of {
                return Some(found);
            }
            other = other.or(Some(found));
        }
    }
    other
}

/// The case of the abbreviated label at `begin`: the one of the label before it (iz
/// članka 5. st. 2.), else what the words before the first of them ask for (prema čl.
/// 118. st. 1. KZ-a, Vidi čl. 5. i čl. 6.). Nothing where st. is no paragraph but a
/// century or a flat: u 19. st. 5. put, Ulica 73, st. 12.
fn case_of_abbreviated(t: Text, label: &str, begin: usize, feminine: bool) -> Option<Case> {
    // čl. 5., a ne čl. 6., kao i čl. 7., a posebno čl. 8.
    const LINKS: [&str; 11] =
        ["a", "ne", "kao", "ni", "niti", "nego", "posebno", "posebice", "osobito", "naročito", "pogotovo"];
    if label == "st" && is_flat(t, begin) {
        return None;
    }
    let (mut word, mut begin) = (label.to_owned(), begin);
    for _ in 0..12 {
        let (mut place, mut joined) = (begin, false);
        for _ in 0..3 {
            let before = t.prev_word(place);
            let link = latin(&before.word).to_lowercase();
            let joins = JOINING.contains(&link.as_str());
            // KZ-a, 5.a, and a part named by a letter: iz odjeljka A toč. 3.
            let written_on = matches!(t.at(before.begin.wrapping_sub(1)), b'-' | b'.' | b'0'..=b'9');
            let name = link == "a" && !t.lowercase_at(before.begin);
            if !joins && !LINKS.contains(&link.as_str()) || written_on || name {
                break;
            }
            // Prema čl. 5. rok je 30 dana, a čl. 6. propisuje: a clause of its own
            if link == "a" && place == begin {
                return Some(Case::Nominative);
            }
            // povrijeđen je i čl. 13., primjenjuje se i čl. 6.: also
            if joins && is_predicate_word(&latin(&t.prev_word(before.begin).word).to_lowercase()) {
                break;
            }
            joined |= joins;
            place = before.begin;
        }
        let linked = joined;
        let behind = t.blanks_begin(place);
        let comma = t.has_before(behind, ",") || t.has_before(behind, ";") && t.lowercase_at(begin);
        joined |= comma;
        let own = depth(&word);
        let mut above = citation_before(t, place);
        if let Some(found) = &above
            && own < depth(&found.word)
        {
            // prema stavu 2. čl. 5.; but Prema čl. 5. st. 1., čl. 6. i čl. 7.
            let equal = if joined { cited_before(t, found.begin, own) } else { None };
            let equal = equal.filter(|equal| depth(&equal.word) == own);
            if equal.is_none() && (!joined || comma) {
                return Some(Case::Genitive);
            }
            above = equal.or(above);
        } else if above.is_none() && joined {
            above = cited_before(t, place, own);
        }
        match above {
            Some(above) if above.abbreviated => (word, begin) = (above.word, above.begin),
            Some(above) => {
                let ending = ending_of(&above.word);
                let plural = ["cima", "vima", "ama", "zima"].iter().any(|tail| above.word.ends_with(tail));
                let locative = plural && before_label(t, above.begin).locative;
                return Some(if locative { Case::Locative } else { Case::of(ending) });
            }
            None => {
                let number = t.has_before(behind, ".") || t.is_digit(behind.wrapping_sub(1));
                if word == "st" && (comma || number) {
                    return None;
                }
                let listed = if linked { case_of_list(t, place) } else { None };
                return Some(listed.unwrap_or_else(|| governed_case(t, begin, feminine)));
            }
        }
    }
    Some(Case::Genitive)
}

/// Whether the abbreviated label at `begin` is what is amended: U čl. 5. st. 2. mijenja se
/// i glasi, U Pravilniku o radu čl. 5. mijenja se. Not the article of a paragraph (Stavak
/// 2. čl. 5. mijenja se), nor where something in it is (U čl. 5. briše se riječ).
fn is_amended(t: Text, label: &str, begin: usize, case: &Case) -> bool {
    if let Some(above) = citation_before(t, begin) {
        return depth(&above.word) <= depth(label);
    }
    if t.has_before(t.blanks_begin(begin), ",") {
        return true;
    }
    let governor = latin(&t.prev_word(begin).word);
    if !matches!(case, Case::Genitive) || WITH_GENITIVE.contains(&governor.as_str()) {
        return false;
    }
    // The first word of the sentence, also behind its number: 1. U Pravilniku
    let (mut pos, mut first, mut second) = (begin, String::new(), String::new());
    for _ in 0..40 {
        let Some((word, place)) = word_back(t, pos) else {
            break;
        };
        pos = place.begin;
        second = std::mem::replace(&mut first, word);
    }
    first == "u" || second == "u" && first.starts_with(|c: char| c.is_ascii_digit())
}

/// Whether "st." at `begin` is a flat behind a comma: Ulica 5, st. 3.; Ulica 5, III.
/// kat, st. 3.; ulica bb, st. 3. Not behind the number of an article (čl. 5, st. 2.) or
/// of a law (KZ/97, st. 2.).
fn is_flat(t: Text, begin: usize) -> bool {
    const PLACES: [&str; 12] = [
        "bb",
        "kat",
        "katu",
        "sprat",
        "spratu",
        "prizemlje",
        "prizemlju",
        "ulaz",
        "potkrovlje",
        "suteren",
        "zgrada",
        "lamela",
    ];
    let end = t.blanks_begin(begin);
    if !t.has_before(end, ",") || citation_before(t, end - 1).is_some() {
        return false;
    }
    let before = t.prev_word(end - 1);
    let written = t.str(before.begin, before.end);
    let of_law = t.at(before.begin.wrapping_sub(1)) == b'/' && t.after_letter(before.begin.wrapping_sub(1));
    let number = written.starts_with(|c: char| c.is_ascii_digit()) && !of_law;
    let roman = !written.is_empty() && written.bytes().all(|b| b"IVX".contains(&b));
    let letter = written.chars().count() == 1 && t.at(before.begin.wrapping_sub(1)) != b'-';
    number || roman || letter || PLACES.contains(&latin(&before.word).to_lowercase().as_str())
}

/// The present of the verbs that stand before an article, but those of is_verb()
#[rustfmt::skip]
const CITING_VERBS: &[&str] = &[
    "osporava", "osporavaju", "pobija", "pobijaju", "tumači", "tumače", "obrazlaže", "obrazlažu", "usvaja",
    "usvajaju", "povlači", "povlače", "nameće", "ukida", "poništava", "unosi", "unose", "navode", "predlažu",
    "zahtijevaju", "zahtevaju", "citira", "citiraju", "objašnjavaju", "primijeni", "primijene",
    "povrijedi", "prekrši", "prekrše", "poštuje", "poštuju", "dopunjava", "dopunjavaju", "zamjenjuje",
    "zamenjuje", "utvrđuje", "utvrđuju", "stavlja", "zloupotrebljava", "povređuje", "povređuju", "ispuni",
    "ispune", "proglasi", "uvede", "uvode", "izmijeni", "obrađuje", "sadrže", "obuhvaćaju",
];

/// Whether "i" behind `word` is "also": primjenjuje se i čl. 6., vidi i čl. 6.
fn is_predicate_word(word: &str) -> bool {
    ["se", "je", "su", "nije", "nisu", "bi", "već", "tako", "vidi", "vidjeti", "videti"].contains(&word)
        || ["krši", "krše"].contains(&word)
        || CITING_VERBS.contains(&word)
        || is_verb(word)
        || is_command("", word)
}

/// The case of a list whose first members are laws without an article: Na temelju Zakona
/// o proračunu (NN 144/21) i čl. 32. Statuta, Prema Zakonu o radu i čl. 5. Pravilnika.
/// Nothing at the head of a sentence.
fn case_of_list(t: Text, begin: usize) -> Option<Case> {
    let (mut pos, mut words) = (begin, 0);
    for _ in 0..60 {
        let Some((word, place)) = word_back(t, pos) else {
            break;
        };
        words += 1;
        if ["temelju", "osnovu", "osnovi", "temeljem"].contains(&word.as_str()) {
            break;
        }
        if WITH_DATIVE.contains(&word.as_str()) {
            return Some(Case::Locative);
        }
        pos = place.begin;
    }
    (words > 0).then_some(Case::Genitive)
}

/// Whether the law provides something in the article at `begin`, which is then in the
/// instrumental: Čl. 8. ZOO-a propisano je da, Čl. 5. propisuje se
fn provides_behind(t: Text, begin: usize) -> bool {
    const CLAUSES: [&str; 10] = ["ako", "da", "koji", "koja", "koje", "jer", "što", "kad", "kada", "gdje"];
    let (mut pos, mut last) = (begin, String::new());
    for _ in 0..14 {
        while pos < t.len() && !t.is_word(pos) {
            // (a bracket around the label alone: Direktivom (čl. 6.) utvrđuje se)
            if matches!(t.at(pos), b'\n' | b'!' | b'?' | b':' | b';' | b')') {
                return false;
            }
            pos += 1;
        }
        let word = t.next_word(pos);
        let name = latin(word.word).to_lowercase();
        let next = latin(t.next_word(word.end).word);
        if name.is_empty() || CLAUSES.contains(&name.as_str()) {
            return false;
        }
        if name.ends_with('o') && is_provided(&name) {
            return last == "je" || next == "je";
        }
        if next == "se" || is_verb(&name) {
            return next == "se" && PROVIDING.contains(&name.as_str());
        }
        (pos, last) = (word.end, name);
    }
    false
}

/// What is in the instrumental: kazna propisana čl. 5. (but propisivanje, uređenje)
#[rustfmt::skip]
const PROVIDED: &[&str] = &[
    "propisan", "predviđen", "utvrđen", "određen", "definiran", "definisan", "uređen", "obuhvaćen", "zajamčen",
    "zajemčen", "garantovan", "garantiran", "zagarantovan", "zagarantiran", "reguliran", "regulisan", "zabranjen",
    "uspostavljen", "zaštićen", "sankcioniran", "sankcionisan", "inkriminiran", "inkriminisan", "kažnjiv",
    "osnovan", "zadan", "nametnut", "dopušten", "zatražen", "ustanovljen",
];

fn is_provided(word: &str) -> bool {
    PROVIDED.iter().any(|stem| word.strip_prefix(stem).is_some_and(|tail| !tail.starts_with('j')))
}

/// Kako se zahtijeva čl. 5.
#[rustfmt::skip]
const PROVIDING: &[&str] = &[
    "zahtijeva", "zahteva", "propisuje", "propisuju", "predviđa", "predviđaju", "utvrđuje", "utvrđuju", "određuje",
    "određuju", "uređuje", "uređuju", "regulira", "reguliraju", "reguliše", "regulišu", "jamči", "jamče",
];

/// The case the words before `begin` ask of an abbreviated label there, `feminine` or
/// not. Measured on the words written out, which show it (članak, članku; ISSUES.md
/// I-170): "na" governs the accusative but for what rests on something, and what a law
/// provides (propisano, predviđeno) the instrumental. Behind another word, mostly a
/// noun, the genitive.
fn governed_case(t: Text, begin: usize, feminine: bool) -> Case {
    // Vidi i čl. 5., (posebno čl. 234.)
    #[rustfmt::skip]
    const ADVERBS: &[&str] = &[
        "i", "ili", "te", "a", "ne", "ni", "niti", "posebno", "posebice", "osobito", "naročito", "također", "takođe",
        "takodje", "samo", "upravo", "čak", "još", "primjerice", "npr", "odnosno", "zatim", "isključivo", "jedino",
        "ponovno", "ponovo", "opet", "uključujući", "konkretno", "izričito", "izravno", "neposredno", "direktno",
    ];
    // Behind which the label is the subject
    #[rustfmt::skip]
    const SUBJECT_BEHIND: &[&str] = &[
        "se", "je", "su", "nije", "nisu", "jest", "jeste", "bi", "li", "da", "jer", "ako", "kad", "kada", "dok",
        "što", "ali", "nego", "već", "kako", "kao", "bio", "bila", "biti", "bude", "budu", "postaje", "postaju",
        "postao", "postala", "ostaje", "ostaju", "važiti", "vrijediti", "vrediti", "nedostaje", "nedostaju", "prestaje", "prestaju", "glasi", "glase",
        "govori", "kaže", "slijedi", "sledi", "važi", "važe", "vrijedi", "vrijede", "vredi", "vrede", "stoga", "zato",
        "dakle", "međutim", "iako", "premda", "mada", "pošto", "tako", "time", "tada", "onda", "ipak", "gdje", "gde",
        "budući", "ovdje", "ovde", "sada", "ujedno",
    ];
    // The words that agree with it, in the nominative and the accusative of both genders
    #[rustfmt::skip]
    const AGREEING: &[&str] = &[
        "ovaj", "taj", "onaj", "novi", "stari", "cijeli", "ceo", "čitav", "isti", "svaki", "važeći", "postojeći",
        "sljedeći", "sledeći", "sporni", "važni", "ključni", "glavni", "njegov", "njezin", "njen", "njihov", "svoj",
        "naš", "vaš", "koji", "jedan", "jedini", "posljednji", "poslednji", "zadnji", "dosadašnji", "raniji",
        "prijašnji", "sadašnji", "mjerodavni", "merodavni", "predmetni", "prethodni", "naredni", "osnovni", "dodat",
    ];
    const ACCUSATIVE: [&str; 7] = ["za", "uz", "kroz", "niz", "vidi", "krši", "krše"];
    const INSTRUMENTAL: [&str; 7] = ["s", "sa", "pod", "nad", "pred", "među", "medju"];
    // Tužitelj temelji zahtjev na čl. 5., Inzistira na čl. 5.
    #[rustfmt::skip]
    const RESTING: &[&str] = &[
        "temelji", "temelje", "temeljen", "temeljil", "temeljio", "temeljit", "utemelj", "zasni", "zasno", "počiva",
        "bazir", "osniva", "osnovan", "inzist", "insist", "ustra", "zadrž",
    ];
    // Poziva se na čl. 5., u odnosu na čl. 5.
    #[rustfmt::skip]
    const DIRECTED: &[&str] = &[
        "poziv", "pozv", "ukaz", "ukaž", "odnos", "odnes", "upuć", "uput", "obaz", "osvrn", "osvrt", "oslan", "oslon",
        "obzir", "pogled", "amandman", "primjed", "primed", "pozorn", "pažnj", "utječ", "utjec", "utič", "utic",
    ];
    // (dio čl. 5., pravila čl. 5., mimo čl. 5.)
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "dio", "udio", "posao", "smisao", "ugao", "pravila", "mjerila", "merila", "mjerilo", "merilo", "načela",
        "dijela", "dela", "tijela", "tela", "odijela", "mimo", "pravilo", "načelo", "dijelo", "djelo", "djela",
        "cijelo", "vrela", "sela", "strana", "hrana", "poput",
    ];
    // Nouns with the last letters of a participle or an infinitive, also in -i: predmet
    // čl. 5., uvjeti čl. 5.
    #[rustfmt::skip]
    const LIKE_PARTICIPLES: &[&str] = &[
        "uvjet", "predmet", "paket", "budžet", "kabinet", "savjet", "savet", "promet", "statut", "institut", "minut",
        "put", "amandman", "organ", "plan", "stan", "dan", "član", "građan", "stran", "obran", "odbran", "primjen",
        "primen", "izmjen", "izmen", "zamjen", "zamen", "promjen", "promen", "rezultat", "mandat", "certifikat",
        "sertifikat", "kandidat", "advokat", "format", "kredit", "limit", "deficit", "sat", "element", "identitet",
        "prioritet", "autoritet", "subjektivitet", "ocjen", "ocen", "procjen", "procen", "cijen", "cen",
    ];
    // Nouns that are verbs too: o bitnoj povredi čl. 5., but da povredi čl. 5.
    #[rustfmt::skip]
    const NOUN_OR_VERB: &[&str] = &[
        "povredi", "primene", "primeni", "izmeni", "izmene", "zameni", "zamene", "promeni", "promene", "promijeni",
        "dopuni", "dopune", "objavi", "objave", "prijavi", "prijave", "potvrdi", "potvrde", "provjeri", "proveri",
        "dodjeli", "dodeli", "podjeli", "podeli", "odredi", "obradi", "obrade", "ocijeni", "oceni", "ocene",
    ];
    // (a dash is none: Zahtjev za prethodnu odluku – čl. 99.)
    let word_before = |begin: usize| {
        let word = t.prev_word(begin);
        let name =
            if word.word.contains(char::is_alphanumeric) { latin(&word.word).to_lowercase() } else { String::new() };
        (name, word)
    };
    let tailed =
        |word: &str, tails: &[&str]| tails.iter().any(|tail| word.len() > tail.len() + 1 && word.ends_with(tail));
    let noun = |word: &str| {
        NOUNS.contains(&word)
            || LIKE_PARTICIPLES.iter().any(|stem| ["", "i"].contains(&word.strip_prefix(stem).unwrap_or("-")))
    };
    let participle = |word: &str| {
        const TAILS: &[&str] = &[
            "io", "ao", "eo", "uo", "ila", "ala", "ela", "ula", "ili", "ali", "eli", "uli", "ilo", "alo", "elo", "ulo",
        ];
        tailed(word, TAILS) && !NOUNS.contains(&word)
    };
    let prepositions = [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, &INSTRUMENTAL, &["za", "uz", "kroz", "niz"]];
    let is_preposition = |word: &str| prepositions.iter().any(|words| words.contains(&word));
    let (mut word, mut place) = word_before(begin);
    for _ in 0..4 {
        if !ADVERBS.contains(&word.as_str()) || t.at(place.begin.wrapping_sub(1)) == b'-' {
            break;
        }
        (word, place) = word_before(place.begin);
    }
    let (above, above_place) = word_before(place.begin);
    // U navedenom čl. 5., sa spornim čl. 5. (but s odredbom čl. 5., a noun)
    let adjective = |locative: bool| match (feminine, locative) {
        (false, true) => word == "tom" || tailed(&word, &["om", "em"]),
        (false, false) => tailed(&word, &["im"]),
        (true, true) => tailed(&word, &["oj"]),
        (true, false) => {
            ["ovom", "tom", "istom", "navedenom", "prethodnom", "spornom", "novom"].contains(&word.as_str())
        }
    };
    let is_locative = |word: &str| WITH_LOCATIVE.contains(&word) || WITH_DATIVE.contains(&word);
    if is_locative(&word) && word != "na" || adjective(true) && is_locative(&above) {
        return Case::Locative;
    }
    if INSTRUMENTAL.contains(&word.as_str()) || adjective(false) && INSTRUMENTAL.contains(&above.as_str()) {
        return Case::Instrumental;
    }
    let word = word.as_str();
    let above = above.as_str();
    // protivna čl. 5.
    if ["suprotn", "protivn"].iter().any(|stem| word.starts_with(stem)) {
        return Case::Locative;
    }
    if word == "na" {
        let mut pos = place.begin;
        for step in 0..40 {
            let Some((word, place)) = word_back(t, pos) else {
                break;
            };
            if DIRECTED.iter().any(|stem| word.starts_with(stem)) {
                return Case::Accusative;
            }
            // (Tužitelj se osnovano poziva na)
            let adverb = step > 0 && ["osnovano", "neosnovano"].contains(&word.as_str());
            if !adverb && RESTING.iter().any(|stem| word.starts_with(stem)) {
                return Case::Locative;
            }
            pos = place.begin;
        }
        // Na čl. 5. Zakona temelji se zahtjev
        let mut pos = begin;
        for _ in 0..if above.is_empty() { 16 } else { 0 } {
            while pos < t.len() && !t.is_word(pos) {
                pos += 1;
            }
            let word = t.next_word(pos);
            let name = latin(word.word);
            if RESTING.iter().any(|stem| name.starts_with(stem)) {
                return Case::Locative;
            }
            pos = word.end;
        }
        return Case::Accusative;
    }
    if is_provided(word) || ["je", "su"].contains(&word) && is_provided(above) {
        return Case::Instrumental;
    }
    // (posebno njezinim čl. 5.)
    const WITH_THIS: [&str; 8] = ["ovim", "tim", "istim", "novim", "navedenim", "njegovim", "njezinim", "njenim"];
    if above == "se" && PROVIDING.contains(&word) || !feminine && WITH_THIS.contains(&word) {
        return Case::Instrumental;
    }
    let further = word_before(above_place.begin).0;
    let further = further.as_str();
    let known = CITING_VERBS.contains(&word) || is_verb(word);
    let homograph = NOUN_OR_VERB.contains(&word);
    // Jednoglasno se usvaja toč. 3., se ne primjenjuje toč. 5.
    if (known || homograph) && word != "tiče" && (above == "se" || above == "ne" && further == "se") {
        return Case::Nominative;
    }
    match (above, word) {
        // Stavljam na glasanje čl. 5.
        ("na", "glasanje" | "glasovanje" | "znanje") => return Case::Accusative,
        // Do stupanja na snagu čl. 5.
        ("na", "snagu" | "snazi") if ["stupanj", "ostank", "ostanak"].iter().any(|stem| further.starts_with(stem)) => {
            return Case::Genitive;
        }
        // Ne dovodeći u pitanje čl. 5., uzimajući u obzir čl. 5.
        ("u", "pitanje" | "obzir" | "vidu") => return Case::Accusative,
        // Stupa na snagu čl. 5., Stavlja se van snage čl. 5. (but stavljanje van snage čl. 5.)
        (_, "snagu" | "snazi") => return Case::Nominative,
        ("van" | "izvan", "snage") if further == "se" => return Case::Nominative,
        // Prekršio je toč. 5.
        (_, "je" | "su" | "sam" | "smo") if participle(above) => return Case::Accusative,
        // pridržavati se čl. 5., što se tiče čl. 5.
        (_, "se") if ["pridržav", "drž", "tič", "odri"].iter().any(|stem| above.starts_with(stem)) => {
            return Case::Genitive;
        }
        ("se", "tiče") => return Case::Genitive,
        _ => {}
    }
    // (NN 93/14 čl. 5., ZOR čl. 5., but IZJAVA IZ ČL. 5.)
    let written = t.str(place.begin, place.end);
    let capitals = |word: &str| word.chars().all(|c| c.is_uppercase() || c.is_ascii_digit());
    let short = written.chars().count() > 1 && capitals(written) && t.lowercase_at(begin);
    if word.is_empty() && provides_behind(t, begin) {
        return Case::Instrumental;
    }
    if word.is_empty() || short || t.is_digit(place.begin) || SUBJECT_BEHIND.contains(&word) {
        return Case::Nominative;
    }
    // Odredbe Čl. 5. ovog Ugovora, but Prijedlog uredbe Čl. 5.: a heading
    // (of a century the number itself: почетком 19. ст., which the step past its period cut
    // in the middle of a Cyrillic letter; ISSUES.md I-280)
    let number = if t.is_digit(begin) { begin } else { t.skip_spaces(t.next_word(begin).end + 1) };
    let number_end = t.digits_end(number);
    let after = number_end + usize::from(!t.is_word(number_end));
    let next = t.next_word(after);
    let goes_on = !next.word.is_empty() && (next.lowercase || law_follows(t, number, after));
    let heading = !(t.lowercase_at(begin) || capitals(written) || goes_on);
    // Behind a preposition stands a noun: o dopuni čl. 5., u prijavi čl. 5., o izmjeni i
    // dopuni čl. 5.
    let governed =
        is_preposition(above) || above == "i" && is_preposition(&word_before(word_before(above_place.begin).1.begin).0);
    const BEFORE_VERBS: [&str; 10] = ["da", "ako", "ko", "tko", "koji", "koja", "koje", "li", "će", "ne"];
    let named = homograph && !above.is_empty() && !BEFORE_VERBS.contains(&above);
    if (governed || named || noun(word)) && !ACCUSATIVE.contains(&word) {
        return if heading { Case::Nominative } else { Case::Genitive };
    }
    // Osporeni čl. 5., Sud nalazi da je povrijeđen čl. 6., Usvojena je toč. 3.
    #[rustfmt::skip]
    const FEMININE: &[&str] = &[
        "ova", "ta", "nova", "stara", "sporna", "navedena", "prethodna", "sljedeća", "sledeća", "dosadašnja", "ranija",
        "njegova", "njezina", "njena", "cijela", "cela", "ista", "osporena", "sama",
    ];
    let greatest = word.starts_with("naj") && word.ends_with(if feminine { "ija" } else { "iji" });
    let agrees = if greatest {
        true
    } else if feminine {
        FEMININE.contains(&word)
            || tailed(word, &["ena", "ana", "uta", "eta"])
                && ["je", "nije", "bi", "bila", "biti", "bude"].contains(&above)
    } else {
        AGREEING.contains(&word) || tailed(word, &["eni", "ani", "uti", "en", "an", "ut", "et"])
    };
    if agrees {
        return Case::Nominative;
    }
    // (za proračunsku stavku 5.)
    const FEMININE_OBJECT: [&str; 9] =
        ["ovu", "tu", "novu", "istu", "navedenu", "spornu", "njegovu", "njezinu", "njenu"];
    if feminine && (FEMININE_OBJECT.contains(&word) || tailed(word, &["sku"])) {
        return Case::Accusative;
    }
    let infinitive = tailed(word, &["ati", "iti", "eti", "uti"]) && word.len() > 4;
    let first_person = tailed(word, &["emo", "imo", "amo", "vam", "iram", "ujem", "ćam", "žem", "dam"]);
    // (Molim vas da obrišete stavku 3.)
    let second_person = ["da", "ako", "li"].contains(&above) && word.ends_with("te");
    // Primjenjujući čl. 5., povrijedivši čl. 5.
    let adverb = tailed(word, &["ući", "eći", "vši"]);
    // Pogledaj čl. 5. (a command to one person only at the head: o prijavi čl. 5.)
    let command = is_command("", word) && (word.ends_with("te") || above.is_empty());
    let verb =
        known || homograph || participle(word) || command || adverb || infinitive || first_person || second_person;
    if verb || ACCUSATIVE.contains(&word) {
        Case::Accusative
    } else if !heading || WITH_GENITIVE.contains(&word) {
        Case::Genitive
    } else {
        Case::Nominative
    }
}

/// The label the number at `start` belongs to: the word before it or, across
/// other numbers, one in the plural (u točkama 6. do 10. i 15., članci 5. do 7. i
/// 9. do 12., točke od 1. do 5.).
fn numbered_label(t: Text, start: usize) -> Option<Label> {
    let (mut pos, mut across, mut from) = (start, false, false);
    for _ in 0..24 {
        // (članove 5-7. i 9.)
        if across && let Some(dash) = ["-", "–", "—"].iter().find(|dash| t.has_before(pos, dash)) {
            pos -= dash.len();
        }
        let mut before = t.prev_word(pos);
        before.capital |= char::from_u32(t.code_point_at(before.begin)).is_some_and(char::is_uppercase); // Члан
        let last = if before.end > 0 { t.at(before.end - 1) } else { 0 };
        let digits_end = before.end - usize::from(last == b'.');
        let digits = (0..digits_end).rev().take_while(|&k| t.is_digit(k)).count();
        if digits > 0 {
            across = true;
            pos = digits_end - digits;
            continue;
        }
        // (članci 5.a, 5.b i 5.c)
        if let Some(begin) = t.lettered_number(&before) {
            across = true;
            pos = begin;
            continue;
        }
        let word = latin(&before.word).to_lowercase();
        if word.is_empty() {
            let listed = |end: usize| {
                t.is_digit(end - 1) || t.at(end - 1) == b'.' || t.lettered_number(&t.prev_word(end)).is_some()
            };
            if last == b',' && before.end > 1 && listed(before.end - 1) {
                pos = before.end - 1;
                continue;
            }
            // (Na osnovu čl. 5. i 6. Zakona o radu)
            let short = (last == b'.' && !from).then(|| t.prev_word(before.end - 1))?;
            let word = latin(&short.word).to_lowercase();
            // (t. behind the number of another: čl. 5. t. 3.)
            let named =
                ABBREVIATED.contains(&word.as_str()) || word == "t" && citation_before(t, short.begin).is_some();
            // (SK.19-ST.35., the numbers of drawings)
            let named = named && t.at(short.begin.wrapping_sub(1)) != b'-';
            return named.then_some(Label { word, raw: short, across, from, abbreviated: true });
        }
        if JOINING.contains(&word.as_str()) || word == "od" {
            from |= word == "od";
            pos = before.begin;
            continue;
        }
        label(&word)?;
        // Temperatura je 36 točka 6.: the decimal point; but članak 5 točka 6.
        if pos == start && !before.capital && ["točka", "tačka"].contains(&word.as_str()) {
            let whole = t.digits_begin(t.blanks_begin(before.begin));
            if whole < t.blanks_begin(before.begin) && numbered_label(t, whole).is_none() {
                return None;
            }
        }
        let plural = ["ci", "ke", "aka", "ma", "ovi", "ova", "ove", "zi", "fi", "ni", "si", "lja", "eje"]
            .iter()
            .any(|tail| word.ends_with(tail));
        return (pos == start || plural).then_some(Label { word, raw: before, across, from, abbreviated: false });
    }
    None
}

/// What stands before a label with a number.
#[derive(Default)]
struct BeforeLabel {
    /// The label has a number before it that is not another label's: 2. stavak 5.
    /// simfonije, but članka 5. stavka 2.
    numbered: bool,
    /// Another label stands before it, and whether it is in the genitive: članak 33.
    /// stavke 1. i 2., iz članka 5. točke 1. i 2.
    behind_label: bool,
    genitive: bool,
    /// The preposition or the label before it asks for the dative or the locative:
    /// u točkama 3. i 4.
    locative: bool,
}

/// Goes back from the label at `begin` over the numbers of other labels and the
/// words that agree with it (u svim ovim točkama) to the word that governs it.
fn before_label(t: Text, begin: usize) -> BeforeLabel {
    const ADVERBS: [&str; 10] =
        ["gore", "dolje", "dole", "prethodno", "ranije", "već", "naprijed", "napred", "niže", "također"];
    let mut found = BeforeLabel::default();
    let (mut pos, mut over_numbers, mut joined) = (begin, false, false);
    for step in 0..16 {
        let before = t.prev_word(pos);
        let last = t.at(before.end.wrapping_sub(1));
        let dotted = before.end > 0 && last == b'.';
        let digits_end = before.end - usize::from(dotted);
        let digits = (0..digits_end).rev().take_while(|&k| t.is_digit(k)).count();
        if digits > 0 {
            // (Direktiva 2005/14 svojim člancima 2. i 4.; U Zakonu iz 2014. članak 5.)
            if step > 0 && !over_numbers && !joined || digits > 3 {
                return found;
            }
            // (članaka 9. do 12. i članka 15.: a new phrase behind the i)
            found.numbered |= dotted && !joined;
            over_numbers = true;
            pos = digits_end - digits;
            continue;
        }
        let word = latin(&before.word).to_lowercase();
        if word.is_empty() {
            if last == b',' && (over_numbers || step == 0) {
                joined |= step == 0;
                pos = before.end - 1;
                continue;
            }
            // (čl. 5. stavka 2.)
            found.numbered &= !(dotted && before.end > 1 && t.after_letter(before.end - 1));
            return found;
        }
        found.locative = WITH_LOCATIVE.contains(&word.as_str()) || WITH_DATIVE.contains(&word.as_str());
        if let Some(ending) = label(&word) {
            found.numbered = false;
            found.behind_label = true;
            if !["cima", "vima", "ama"].iter().any(|tail| word.ends_with(tail)) {
                found.locative = ["om", "oj"].contains(&ending);
                found.genitive = ["og", "e"].contains(&ending);
                return found;
            }
        } else if JOINING.contains(&word.as_str()) || over_numbers && word == "od" {
            joined |= step == 0;
        } else if over_numbers || !word.ends_with("im") && word != "svima" && !ADVERBS.contains(&word.as_str()) {
            return found;
        }
        pos = before.begin;
    }
    found
}

/// The names of laws and contracts in the genitive, the masculine and neuter
/// ones and the feminine ones, which are also a plural that begins a sentence:
/// Član 12. Odluke se donose.
#[rustfmt::skip]
const LAWS: &[&str] = &[
    "zakona", "zakonika", "ustava", "pravilnika", "ugovora", "statuta", "sporazuma", "protokola", "poslovnika",
    "kodeksa", "pakta", "priloga", "aneksa", "zaključka",
];
#[rustfmt::skip]
const LAWS_OR_PLURAL: &[&str] = &[
    "uredbe", "konvencije", "direktive", "povelje", "odluke", "naredbe", "deklaracije", "rezolucije", "pravila",
    "uvjeta", "uslova", "uputa", "uputstva", "smjernica", "smernica", "tarife",
];

/// Whether the name of a law or a contract in the genitive stands at `pos`, behind
/// the number of its article at `start`, also with a capital: u članku 5. Zakona o
/// radu, članka 2. Kaznenog zakona, prema članku 230. KZ-a.
fn law_follows(t: Text, start: usize, pos: usize) -> bool {
    #[rustfmt::skip]
    const NOT_ADJECTIVES: &[&str] = &[
        "ove", "ovog", "ovoga", "te", "tog", "toga", "iste", "istog", "istoga", "sve", "prve", "prvog", "ostale",
        "druge", "nove", "takve", "pojedine", "navedene", "određene", "prijedlog", "predlog", "prilog", "nalog",
        "razlog", "katalog", "zalog",
    ];
    let first = t.next_word(pos);
    if first.lowercase {
        return false;
    }
    if t.at(first.end) == b'-' && first.word.chars().filter(|c| c.is_uppercase()).count() > 1 {
        return latin(t.letters_at(first.end + 1)) == "a"; // KZ-a, ЗОО-а, ObZ-a
    }
    // čl. 228. KZ/11, čl. 154. ZPP tuženik je dužan, but u čl. 5. ZPP propisuje
    if is_short_law(first.word) {
        let next = latin(t.next_word(first.end).word);
        return t.at(first.end) == b'/'
            || !["je", "su", "nije", "nisu", "se", "će"].contains(&next.as_str()) && !is_verb(&next);
    }
    let (mut law, mut masculine, mut feminine, mut plural) = (first, false, false, false);
    for _ in 0..3 {
        let word = latin(law.word).to_lowercase();
        let word = word.as_str();
        if !feminine && !plural && LAWS.contains(&word) {
            return true;
        }
        if !masculine && LAWS_OR_PLURAL.contains(&word) {
            let next = t.next_word(law.end);
            let verb = latin(next.word);
            let subject = next.lowercase
                && (["se", "su", "nisu", "će", "mogu", "moraju", "ne"].contains(&verb.as_str()) || is_verb(&verb));
            return !subject
                && numbered_label(t, start).is_some_and(|label| {
                    let before = t.prev_word(label.raw.begin);
                    let numbered = before.end > 1 && t.at(before.end - 1) == b'.' && t.is_digit(before.end - 2);
                    // (Zakona o radu, članka 12. Odluke; (čl. 6. Konvencije))
                    let inside = [",", ";", "("].iter().any(|mark| t.has_before(before.end, mark));
                    !before.word.is_empty() || numbered || inside && t.lowercase_at(label.raw.begin)
                });
        }
        masculine |= ["og", "oga", "eg", "ega"].iter().any(|tail| word.ends_with(tail));
        feminine |= word.ends_with('e');
        plural |= word.ends_with("ih"); // Općih uvjeta poslovanja
        let next = t.next_word(law.end);
        if u8::from(masculine) + u8::from(feminine) + u8::from(plural) != 1
            || NOT_ADJECTIVES.contains(&word)
            || next.begin == law.end
        {
            return false;
        }
        law = next;
    }
    false
}

/// The demonstratives before the name of a law: ovog zakona, Prilog 2. ovoj Uredbi. The
/// number before them counts nothing behind it.
#[rustfmt::skip]
const DEMONSTRATIVES: &[&str] = &[
    "ovog", "ovoga", "ove", "tog", "toga", "te", "istog", "istoga", "iste", "navedenog", "navedene", "ovoj", "ovom",
    "ovome", "toj", "tom", "tome", "istoj", "istom", "navedenoj", "navedenom", "ovim", "tim",
];

/// The ending of the number behind dio and before a law: Dio 2. ovog zakona, u dijelu 2. ovoga
/// Ugovora. Elsewhere the noun behind it is counted (dio 19. stoljeća, dio 3. razreda), so dio
/// is no [`label`] (ISSUES.md I-231).
fn part_ending(t: Text, prev: &str, after: usize) -> Option<&'static str> {
    let ending = match prev {
        "dio" | "deo" | "dijelovi" | "delovi" => "i",
        "dijela" | "dela" => "og",
        "dijelu" | "delu" => "om",
        "dijelom" | "delom" => "im",
        _ => return None,
    };
    let next = t.next_word(after);
    let law = latin(t.next_word(next.end).word);
    let of_time =
        ["mjeseca", "meseca", "tjedna", "stoljeća", "stoleća", "razdoblja", "perioda"].contains(&law.as_str());
    (next.lowercase && DEMONSTRATIVES.contains(&latin(next.word).as_str()) && !of_time).then_some(ending)
}

/// The ending of an ordinal before the genitive of what someone is a member of,
/// which stands at `pos`, behind up to three adjectives: član 3. bataljona, član 1.
/// proleterske udarne brigade, član 3. momčadi. Where `certain`, any noun in -a or
/// -e is one: Bio je član 2. sekcije.
fn member_ending(t: Text, pos: usize, certain: bool) -> Option<&'static str> {
    #[rustfmt::skip]
    const MASCULINE: &[&str] = &[
        "bataljona", "puka", "odreda", "korpusa", "eskadrona", "saziva", "tima", "postava", "kabineta", "sastava",
        "mandata", "odjela", "voda", "koljena", "kolena", "odbora", "kluba", "odjeljenja", "odeljenja", "vijeća",
        "veća", "povjerenstva", "poverenstva", "reda", "senata", "zbora", "ansambla", "predsjedništva",
        "predsedništva",
    ];
    #[rustfmt::skip]
    const FEMININE: &[&str] = &[
        "bojne", "brigade", "čete", "satnije", "pukovnije", "divizije", "armije", "eskadre", "eskadrile", "ekipe",
        "grupe", "skupine", "lige", "generacije", "vlade", "smjene", "smene", "sekcije", "posade", "postrojbe",
        "klase", "kategorije", "zajednice", "internacionale", "momčadi", "komisije", "postave", "garde",
        "garniture", "selekcije", "kolone", "delegacije", "misije", "ekspedicije", "razine", "štafete",
        "reprezentacije", "trupe", "uprave", "linije",
    ];
    let mut next = t.next_word(pos);
    let mut feminine = false;
    for step in 0..4 {
        if !next.lowercase {
            return None;
        }
        let word = latin(next.word);
        let word = word.as_str();
        if MASCULINE.contains(&word) {
            // (član 1. licence kluba: the word in -e was the noun)
            return Some(if feminine { "e" } else { "og" });
        }
        if FEMININE.contains(&word) {
            return Some("e");
        }
        let behind = [NOT_COUNTED, DEMONSTRATIVES, LAWS, LAWS_OR_PLURAL].iter().any(|words| words.contains(&word));
        if behind || label(word).is_some() || is_verb(word) {
            return None;
        }
        let masculine = ["og", "oga", "eg", "ega"].iter().any(|tail| word.ends_with(tail));
        if certain && step == 0 && word.len() > 3 {
            return match last_digit(word) {
                _ if masculine => Some("og"),
                b'a' => Some("og"),
                b'e' => Some("e"),
                _ => None,
            };
        }
        if !masculine && !word.ends_with('e') {
            return None;
        }
        feminine |= !masculine;
        next = t.next_word(next.end);
    }
    None
}

/// The ending of the number at `start` that stands behind a label and before
/// what follows at `after`: stavak 1. primjenjuje se, u članku 5. mijenja se, iz
/// članka 5. stavka 2. ovoga zakona (ISSUES.md I-157). `several` numbers stand
/// behind it (točke 1. i 2.). Nothing where the number counts the word behind it.
fn label_ending(t: Text, start: usize, after: usize, several: bool) -> Option<&'static str> {
    #[rustfmt::skip]
    const ORDINALS: &[&str] = &[
        "prv", "drug", "treć", "četvrt", "pet", "šest", "sedm", "osm", "devet", "deset", "zadnj", "posljednj",
        "poslednj",
    ];
    // What has a number of its own behind any label: završni stavak 9. simfonije,
    // glavna točka 12. redovite sjednice, uvodni članak 3. broja
    #[rustfmt::skip]
    const COUNTED: &[&str] = &[
        "dana", "tjedna", "nedjelje", "nedelje", "sedmice", "mjeseca", "meseca", "godine", "stoljeća", "stoleća",
        "vijeka", "veka", "razreda", "kruga", "kola", "broja", "čina", "faze", "etape", "dionice", "deonice",
        "sjednice", "sednice", "simfonije", "sonate", "koncerta", "kvarteta", "kvinteta", "izdanja", "pjevanja",
        "pevanja", "epizode", "festivala", "ciklusa", "zasjedanja", "zasedanja", "kongresa", "samita", "turnira",
        "prvenstva", "rata", "staze", "rute", "seta", "gema", "kilometra", "polufinala", "četvrtfinala",
        "poluvremena", "kvartala", "polugodišta", "polugođa", "tromjesečja", "tromesečja", "semestra", "runde",
        "četvrtine", "trećine", "emisije", "serije", "utrke", "trke", "vožnje",
    ];
    // What has parts of its own: odlomak 3. stranice, najduže poglavlje 2. knjige
    #[rustfmt::skip]
    const BOOKS: &[&str] = &[
        "poglavlja", "dijela", "dela", "knjige", "sveska", "toma", "sezone", "stranice", "scene",
    ];
    // Whose word before the label shows that it is one of a law: prema članku 14.
    // sjednice su javne, na osnovu člana 90. mandat traje
    #[rustfmt::skip]
    const CITING: &[&str] = &[
        "prema", "po", "osnovu", "osnovi", "temelju", "temeljem", "smislu", "sukladno", "shodno", "saglasno",
        "suprotno", "protivno", "primjenom", "primenom",
    ];
    // Of whom one is a member: Bio je član 2. sekcije
    #[rustfmt::skip]
    const OF_PERSONS: &[&str] = &[
        "je", "bio", "bila", "postao", "postala", "postaje", "kao", "sam", "nije", "bivši", "bivša", "počasni",
        "stalni", "aktivni", "redoviti", "redovni",
    ];
    let Label { word, raw, across, from, abbreviated } = numbered_label(t, start)?;
    let several = several || across;
    // (Prilozi 2.a i 2.b sadrže)
    let glued = t.next_word(after);
    let letter = glued.begin == after && glued.word.chars().count() == 1;
    let after = t.class_letter(after).unwrap_or(if letter { glued.end } else { after });
    let behind = t.next_word(after);
    let next = if behind.lowercase { latin(behind.word) } else { String::new() };
    let next = next.as_str();
    let second = t.next_word(behind.end);
    let second_word = if second.lowercase { latin(second.word) } else { String::new() };
    let second_word = second_word.as_str();
    if is_month_genitive(next) {
        return None;
    }
    let before = t.prev_word(raw.begin);
    let before_word = latin(&before.word).to_lowercase();
    let before_word = before_word.as_str();
    let locative = WITH_LOCATIVE.contains(&before_word) || WITH_DATIVE.contains(&before_word);
    let of_law = || {
        let words = [DEMONSTRATIVES, LAWS, LAWS_OR_PLURAL];
        words.iter().any(|words| words.contains(&next))
            || ["st", "tač", "toč", "t"].contains(&next)
            || label(next).is_some()
    };
    if abbreviated {
        if COUNTED.contains(&next) {
            return None;
        }
        let feminine = !["čl", "st", "tbr"].contains(&word.as_str());
        let case = case_of_abbreviated(t, &word, raw.begin, feminine)?;
        // U čl. 5. st. 2. mijenja se i glasi, U čl. 5. st. 3. postaje st. 4.: the subject
        #[rustfmt::skip]
        const AMENDED: &[&str] = &[
            "mijenja", "mijenjaju", "menja", "menjaju", "briše", "brišu", "dopunjuje", "dopunjuju", "ukida", "ukidaju",
        ];
        let third = t.next_word(second.end);
        let whole = !third.lowercase || ["i", "te", "tako"].contains(&latin(third.word).as_str());
        let subject = ["postaje", "postaju", "glasi", "glase"].contains(&next)
            || AMENDED.contains(&next) && second_word == "se" && whole;
        return Some(
            if subject && is_amended(t, &word, raw.begin, &case) { Case::Nominative } else { case }.ending(feminine),
        );
    }
    // (članci 5. i 6. te 3. stavak članka 7.)
    if across && label(next).is_some() && !t.is_digit(second.begin) {
        return None;
    }
    let cited = CITING.contains(&before_word)
        || ["s", "sa"].contains(&before_word) && latin(&t.prev_word(before.begin).word) == "skladu";
    let of_adjective =
        ["og", "eg", "oga", "e"].iter().any(|tail| next.ends_with(tail)) && !DEMONSTRATIVES.contains(&next);
    // (U poglavlju 3. dana je analiza; Najbolja točka 1. dijela programa)
    let given = next == "dana" && second_word == "je" && locative;
    let of_show = next == "dijela" && second_word == "programa";
    if !cited && !given && (COUNTED.contains(&next) || of_show || of_adjective && COUNTED.contains(&second_word)) {
        return None;
    }
    if word.starts_with("član") && !word.starts_with("člank") && !word.starts_with("članak") && !cited {
        let certain = OF_PERSONS.contains(&before_word) || ["članovi", "članova", "članove"].contains(&word.as_str());
        if let Some(ending) = member_ending(t, after, certain && !of_law()) {
            return Some(ending);
        }
    }
    let part = ["odlom", "odjelj", "odelj"].iter().any(|stem| word.starts_with(stem));
    if BOOKS.contains(&next) && !t.is_digit(second.begin) {
        let governed = [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL, &["kroz", "uz", "i"]]
            .iter()
            .any(|words| words.contains(&before_word));
        let agreed = !governed
            && before_word.len() > 3
            && before_word.ends_with(['e', 'i', 'o'])
            && !NOT_COUNTED.contains(&before_word);
        if part && (!governed || next == "poglavlja") || word.starts_with("poglavlj") && agreed && !is_verb(before_word)
        {
            return None;
        }
    }
    // (iz prvog stavka 5. simfonije)
    let ordinal_word = ORDINALS.iter().any(|stem| {
        before_word
            .strip_prefix(stem)
            .is_some_and(|tail| ["i", "a", "e", "u", "og", "om", "oj", "im", "eg", "em"].contains(&tail))
    });
    let context = before_label(t, raw.begin);
    // (1. Članak 2. mijenja se: the capital begins the sentence)
    // Nor where the sentence ends: Prema stavu prvom člana 45., Pravilo 62. stavak 3.
    if (context.numbered && !raw.capital || ordinal_word) && !next.is_empty() {
        return None;
    }
    // Words that are labels only where a law is spoken of: Aneks 7. ovog sporazuma,
    // but Boli me glava 3. dan
    let uncertain = ["glav", "prilo", "aneks", "doda"].iter().any(|stem| word.starts_with(stem));
    // (U prilogu 2. prikazan je obrazac, but u prilogu 3. emisije)
    let told = locative
        && !next.ends_with('e')
        && !["dan", "put"].contains(&next)
        && ["je", "su", "se", "nije", "nisu", "će"].contains(&second_word);
    let told = told || locative && ["tablica", "tabela", "slika", "obrazac"].contains(&next);
    if uncertain && !(next.is_empty() || of_law() || NOT_COUNTED.contains(&next) || is_verb(next) || told) {
        return None;
    }
    if from {
        return Some(if is_feminine_label(&word) { "e" } else { "og" });
    }
    let at_head = before_word.is_empty() || ["i", "se", "su", "ako"].contains(&before_word);
    let behind_genitive = WITH_GENITIVE.contains(&before_word) && !WITH_INSTRUMENTAL.contains(&before_word);
    let genitive = context.genitive || behind_genitive;
    Some(match word.as_str() {
        // The noun stavka, an item, beside stavak, a paragraph
        "stavka" => {
            let opens = before_word.is_empty()
                && match before.end {
                    0 => true,
                    end => {
                        matches!(t.at(end - 1), b'\n' | b':')
                            || t.at(end - 1) == b'.' && !(end > 1 && t.is_digit(end - 2))
                    }
                };
            const CONJUNCTIONS: [&str; 9] = ["je", "da", "jer", "ako", "kad", "kada", "dok", "što", "ali"];
            // Nedostaje stavka 3. na računu, Najskuplja stavka 3. je plin, Na računu
            // stavka 3. nije; but primjena stavka 3., dopuna stavka 3.
            let adjective = before_word.ends_with("na")
                && !["jena", "mena", "puna", "ina", "strana"].iter().any(|tail| before_word.ends_with(tail))
                || before_word.starts_with("naj") && before_word.ends_with('a');
            let of_place = ["računu", "popisu", "izvodu", "izvatku", "troškovniku", "cjeniku"].contains(&before_word);
            let item = !of_law() && (adjective || of_place || is_verb(before_word));
            let agrees = item || CONJUNCTIONS.contains(&before_word) || FEMININE_DETERMINERS.contains(&before_word);
            // Račun br. 12, stavka 5., (stavka 5.), but točke (b) stavka 1., članka 5.a,
            // stavka 2.
            let named = before_word.is_empty()
                && match t.at(before.end.wrapping_sub(1)) {
                    b'(' | b'-' => true,
                    b',' => t.prev_word(before.end - 1).word.chars().count() > 1,
                    _ => false,
                };
            // Briše se stavka 5., Na popisu je i stavka 5., proračunska stavka 1004.
            let above = t.prev_word(before.begin).word;
            let alone = named
                || ["se", "samo", "još", "bila", "nova"].contains(&before_word)
                || before_word == "i" && ["je", "se"].contains(&above.as_str())
                || before_word.ends_with("ska")
                || raw.capital;
            // (Na temelju članka 5. Zakona o radu, stavka 2.)
            let of_law = || cited_before(t, raw.begin, 0).is_some_and(|above| depth(&above.word) == 0);
            if opens || agrees || alone && !context.behind_label && !of_law() { "a" } else { "og" }
        }
        "stavku" => {
            // Osporavam stavku 3., kliknite na stavku 3., proračunsku stavku 1004.; the
            // paragraph of a law in u stavku 2., točki (b) stavku 1. (Dodao je stavku 3.
            // ovog članka)
            let adjective =
                ["sku", "nu", "nju", "ću", "ovu", "tu", "svaku"].iter().any(|tail| before_word.ends_with(tail));
            let object = adjective || matches!(governed_case(t, raw.begin, true), Case::Accusative);
            if object && !context.behind_label && !of_law() { "u" } else { "om" }
        }
        "stavke" if !several || behind_genitive => "e",
        "stavke" if at_head && !context.behind_label => "a",
        // Pogledajte stavke 3. i 4. na računu
        "stavke" if is_command("", before_word) && !of_law() => "u",
        // (U članku 5. stavci 1. i 2. mijenjaju se: the plural of stavak)
        "stavci" if context.locative && !several && !context.behind_label => "oj",
        // iz alineja 1. i 2.
        _ if word.ends_with("alineja") && (several && !at_head || genitive) => "e",
        // The plural: otvorila je poglavlja 23. i 24.; iz poglavlja 2. i 3.
        _ if several && word.ends_with("poglavlja") => {
            #[rustfmt::skip]
            const NOUNS: [&str; 40] = [
                "sadržaj", "autor", "autori", "dio", "deo", "kraj", "početak", "naslovi", "primjena", "primjene",
                "primjenu", "primena", "primene", "primenu", "odredbe", "odredbi", "tekst", "teksta", "autorica",
                "ispravke", "izmjene", "izmene", "broj", "opseg", "naslov", "sažetak", "gradivo", "rješenja",
                "rešenja", "zahtjevi", "zahtevi", "mjerila", "merila", "zadaci", "pitanja", "pregled", "analiza",
                "popis", "uvod", "tema",
            ];
            if genitive || before_word.ends_with("nje") || NOUNS.contains(&before_word) { "og" } else { "o" }
        }
        // Točke 1. i 2. mijenjaju se: prva i druga; but iz stavka 1. točke 3. i 4.
        _ if several && at_head && !genitive && ending_of(&word) == "e" && word.ends_with('e') => "a",
        // Behind a preposition with the locative, else the instrumental: u člancima
        // 5. i 6., propisano člancima 5. i 6.
        _ if context.locative && word.ends_with("ama") => "oj",
        _ if context.locative && word.ends_with("ima") => "om",
        _ => ending_of(&word),
    })
}

/// Whether the sentence goes on at `pos`, behind blanks, dashes and what opens a
/// bracket or a quotation: članka 5. (u daljnjem tekstu, Članak 10. – stavak 2.
fn goes_on(t: Text, pos: usize) -> bool {
    let mut next = t.skip_spaces(pos);
    loop {
        next = match t.at(next) {
            _ if dash_at(t, next) => next + "–".len(),
            b'(' | b'[' | b'"' | b'-' => next + 1,
            _ if t.is_quotation(next) => next + 1,
            // (IZ ČL. 75. I 76. ZAKONA)
            _ => {
                let word = t.next_word(next);
                let joins = ["I", "ILI", "TE", "DO", "И", "ИЛИ", "ТЕ", "ДО"].contains(&word.word);
                return word.lowercase || joins && t.is_digit(t.skip_spaces(word.end));
            }
        };
        next = t.skip_spaces(next);
    }
}

/// What the period before `pos` is, behind an ordinal that began at `start`: the
/// ordinal's alone, so that it is silent (članak 5., radnik; Radnik (članak 5.) ima),
/// or the end of the sentence too (Vidi članak 5. Dalje). Nothing where it is another
/// sign (5.1, 5./6, 5...) or a small letter follows it.
fn ordinal_period(t: Text, start: usize, pos: usize) -> Option<bool> {
    let mut closed = pos;
    while matches!(t.at(closed), b')' | b']' | b'"') || t.is_quotation(closed) && !t.has(closed, "…") {
        closed += 1;
    }
    if closed > pos {
        let mark = matches!(t.at(closed), b'.' | b',' | b';' | b':' | b'!' | b'?');
        return Some(mark || goes_on(t, closed) || law_follows(t, start, closed));
    }
    match t.at(pos) {
        b',' | b';' | b':' => Some(true),
        b'.' | b'/' | b'-' | b'_' => None,
        // (Članak 5.   poveznica: another item of a screen reader)
        _ if t.is_item_end(pos) => Some(false),
        // (članka 5.Zakona, but 5.a and 5.1)
        _ if t.is_word(pos) => {
            let written_on = t.letters_at(pos).chars().count() > 1 && !t.lowercase_at(pos);
            written_on.then(|| law_follows(t, start, pos))
        }
        _ => (!t.lowercase_at(t.skip_spaces(pos))).then(|| goes_on(t, pos)),
    }
}

/// Whether the number of a label is how many there are of them, and names none: Broj
/// članova 5., Ukupno točaka 12. `several` numbers stand there, and the sentence or a
/// part of it `ends` behind them.
fn counts_labels(t: Text, label: &Label, several: bool, ends: bool) -> bool {
    // The genitives plural that are also the singular's
    #[rustfmt::skip]
    const GENITIVES: &[&str] = &[
        "poglavlja", "priloga", "aneksa", "amandmana", "paragrafa", "alineja", "glava", "točki", "tački",
    ];
    // At the head of a line: Priloga 3. (but Glava 3.)
    const AT_HEAD: [&str; 6] = ["poglavlja", "priloga", "aneksa", "amandmana", "paragrafa", "stavke"];
    #[rustfmt::skip]
    const COUNTING: &[&str] = &[
        "broj", "broja", "broju", "brojem", "ukupno", "ukupan", "ukupnog", "zbroj", "zbir", "koliko", "ima", "imaju",
        "imao", "imala", "imalo", "potrebno", "prisutno", "nazočno", "odsutno",
    ];
    // Usvojeno amandmana 7., Podneto je amandmana 120.
    const DONE: [&str; 4] = ["eno", "ano", "uto", "eto"];
    let word = label.word.as_str();
    let mut before = t.prev_word(label.raw.begin);
    let at_head = before.word.is_empty() && label.raw.capital;
    let mut described = false;
    for _ in 0..3 {
        // Broj usvojenih amandmana 12.
        let skipped = ["je", "su"].contains(&before.word.as_str());
        if !skipped && !latin(&before.word).ends_with("ih") {
            break;
        }
        described |= !skipped;
        before = t.prev_word(before.begin);
    }
    let governor = latin(&before.word).to_lowercase();
    let governor = governor.as_str();
    let plural = ["aka", "ova"].iter().any(|tail| word.ends_with(tail));
    let genitive = plural || GENITIVES.contains(&word);
    if genitive && (COUNTING.contains(&governor) || DONE.iter().any(|tail| governor.ends_with(tail))) {
        return true;
    }
    if several || label.across {
        return false;
    }
    // Sporazum ima i članaka 120., Prilozi 3.
    let named = plural || at_head && AT_HEAD.contains(&word) || ["prilozi", "aneksi"].contains(&word);
    genitive && described || ends && named
}

/// Whether a number without a period of its own stands before the one at `start`: who
/// writes Članci 5 i 6., članak 5 stavak 2. or Vidi članke 3, 5-7. ends the sentence
/// with the last period.
fn is_behind_plain_number(t: Text, start: usize, label: &Label) -> bool {
    let plain = |before: Prev| {
        let end = before.end - usize::from(before.word.is_empty() && t.has_before(before.end, ","));
        let begin = t.digits_begin(end);
        (begin < end).then_some(begin)
    };
    let mut before = t.prev_word(start);
    if JOINING.contains(&latin(&before.word).as_str()) {
        before = t.prev_word(before.begin);
    }
    plain(before).is_some()
        || plain(t.prev_word(label.raw.begin)).is_some_and(|begin| numbered_label(t, begin).is_some())
}

/// The ending of the number from `start` to its period at `end` behind a label, with
/// which its sentence or a part of it ends, and where the ordinal ends: Članak 5.,
/// Prema članku 12. Odluke se donose (the maintainer's answer of 2026-12-25 to the
/// question of ISSUES.md I-157: peti, where it had been pet).
fn label_at_end(r: &NumberReader, t: Text, start: usize, end: usize) -> Option<(&'static str, usize)> {
    let silent = ordinal_period(t, start, end + 1)?;
    let label = numbered_label(t, start)?;
    let number = t.str(start, end);
    // (a footnote's number: stavove20.)
    let note = !silent && label.raw.end == start;
    if group_value(number) == 0 || note || counts_labels(t, &label, false, !silent) {
        return None;
    }
    // Objavio je članak 2019., a knjigu 2020.: a year
    if !is_article(number) {
        return (silent && is_year(number)).then_some(("e", end + 1));
    }
    if !silent {
        if is_behind_plain_number(t, start, &label) {
            return None;
        }
        // Objavio je članak 5. 12.: a date, but Članak 5. 1. Poslodavac je dužan
        let above = t.prev_word(label.raw.begin);
        let heading = label.raw.capital && above.word.is_empty() && !t.has_before(above.end, ",");
        if t.is_digit(t.skip_spaces(end + 1)) && !heading && short_date(r, t, start, false).is_some() {
            return None;
        }
    }
    Some((label_ending(t, start, end + 1, false)?, end + usize::from(silent)))
}

/// The ending behind a label that is known to be one.
fn ending_of(word: &str) -> &'static str {
    label(word).unwrap_or_default()
}

/// The words that join two ordinals of one phrase.
const JOINING: &[&str] = &["i", "ili", "te", "odnosno", "do"];

/// The feminine nouns in -ira; the others so spelled are genitives of masculine ones.
const FEMININE_IRA: [&str; 10] =
    ["lira", "satira", "uvertira", "lektira", "gira", "škira", "sjekira", "sekira", "valkira", "porfira"];

/// The word an ordinal counts whose period ends before `pos`: the next one, or
/// the one behind the letter of a class (3. b razreda) or behind sv. (2. sv. rat).
fn counted_word(t: Text, pos: usize) -> String {
    latin(t.noun_at(t.class_letter(pos).unwrap_or(pos)).word)
}

/// Whether a word names a month or a season, behind which a number of four
/// digits is the year: u rujnu 2000. utakmica je odgođena.
fn is_part_of_year(word: &str) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "maj", "maja", "maju", "majem", "juni", "jun", "juna", "junu", "junom", "juli", "jul", "jula", "julu", "julom",
        "ljeto", "ljeta", "ljeti", "leto", "leta", "leti", "zima", "zime", "zimi", "zimu", "jesen", "jeseni", "ujesen",
        "proljeće", "proljeća", "proleće", "proleća",
    ];
    #[rustfmt::skip]
    const STEMS: [&str; 26] = [
        "siječ", "veljač", "ožujk", "ožujak", "travanj", "travnj", "svibanj", "svibnj", "lipanj", "lipnj", "srpanj",
        "srpnj", "kolovoz", "rujan", "rujn", "listopad", "studen", "prosin", "januar", "februar", "mart", "april",
        "avgust", "august", "septemb", "oktob",
    ];
    WORDS.contains(&word) || STEMS.iter().chain(&["novemb", "decemb"]).any(|stem| word.starts_with(stem))
}

/// Whether the word behind a number of four digits shows what the number counts,
/// so that it is not a year on its own: 1995. godine, 1995. godište, 1000. put,
/// 1700. godišnjica, na 1050. mjestu (ISSUES.md I-155). A year is the default:
/// what stands behind it is mostly the subject or the object of the sentence.
fn is_counted_year(prev: &str, number: &str, noun: &str) -> bool {
    const FEMININE: [&str; 11] = [
        "godišnjic",
        "obljetnic",
        "utakmic",
        "epizod",
        "emisij",
        "stranic",
        "pobjed",
        "pobed",
        "beb",
        "objav",
        "poruk",
    ];
    /// What is counted up to a round number
    #[rustfmt::skip]
    const COUNTED: &[&str] = &[
        "put", "gol", "posjetitelj", "posetilac", "posetioc", "korisnik", "kupac", "kupc", "primjerak", "primjerk",
        "primerak", "primerk", "bod", "koš", "poen",
    ];
    /// The same, but behind 1900 and 2000 it has more often nothing to do with the
    /// number: 2000. član je stranke, Klub je 2000. koncert održao u Splitu
    #[rustfmt::skip]
    const COUNTED_BUT_1900: &[&str] = &[
        "član", "gost", "putnik", "pacijent", "pratitelj", "pratilac", "pratioc", "pretplatnik", "donator", "polaznik",
        "student", "učenik", "dijete", "djetet", "dete", "detet", "beb", "pobjed", "pobed", "vozil", "automobil",
        "susret", "dan", "nastup", "utakmic", "epizod", "emisij", "stranic", "kilometar", "kilometr", "koncert",
        "rođendan", "jubilej", "objav", "poruk", "komentar", "pogodak", "pogotk",
    ];
    if noun.starts_with("godi") && !noun.starts_with("godišnj") {
        return true;
    }
    let value = group_value(number);
    let own = is_possessive(prev) || prev.starts_with("jubilarn");
    // Kept in the years that end so: 1100., 1050., 1025. But Klub je 1950. obljetnicu
    // proslavio is a year, unless it is celebrated: slavi 2000. obljetnicu
    let celebrated = || own || ["slav", "proslav", "obilje", "obele"].iter().any(|stem| prev.starts_with(stem));
    let anniversary = ["godišnjic", "obljetnic"].iter().any(|stem| noun.starts_with(stem))
        && value % 25 == 0
        && (value <= 1800 || celebrated());
    if prev.starts_with("godin") || PHASES.contains(&prev) || is_part_of_year(prev) {
        // Godine 2000. mjesto je bilo; but u godini 1700. obljetnice
        return anniversary && prev.starts_with("godin") && noun.ends_with('e');
    }
    let genitive = WITH_GENITIVE.contains(&prev) && !WITH_INSTRUMENTAL.contains(&prev);
    if is_one_of_stems(noun, &["mjest", "mest"]) {
        // (Već 1400. mjesto ima crkvu: a place on the map)
        return ["na", "s", "sa"].contains(&prev)
            || ["zauz", "osvoj", "drži"].iter().any(|stem| prev.starts_with(stem))
            || value == 1000 && prev == "je"
            || genitive && noun.ends_with('a') && value < 1800;
    }
    let feminine = FEMININE.iter().any(|stem| noun.starts_with(stem));
    // The forms of one of them. Behind a preposition no nominative is counted (Od
    // 1500. član je), and a plural never is (2000. kupci su)
    let one = match last_digit(noun) {
        b'a' if feminine => !(genitive || prev == "u"),
        b'a' => prev != "u",
        b'e' if feminine => genitive || anniversary,
        b'i' => feminine && !genitive,
        b'u' | b'm' => true,
        _ => !(genitive || prev == "u"),
    };
    let mixed = (value == 1900 || value == 2000) && !own;
    // (Sud je 2000. korisniku odobrio naknadu)
    let dative = !feminine && noun.ends_with('u');
    // (Od 2000. nastupa u kazalištu: the verb)
    let is_noun = noun != "nastupa" || ["nakon", "prije", "pre", "poslije", "posle", "uoči"].contains(&prev);
    // (Stjepan je 1000. okrunjen, Papa je 1000. poslao krunu, Prije 1000. crkva je)
    #[rustfmt::skip]
    const PARTICIPLES: [&str; 18] = [
        "io", "ao", "eo", "uo", "ila", "ala", "ela", "ula", "ili", "ali", "eli", "uli", "ile", "ale", "ele", "ule",
        "jen", "nut",
    ];
    let happened = PARTICIPLES.iter().any(|tail| noun.ends_with(tail))
        || genitive && ["ija", "kva"].iter().any(|tail| noun.ends_with(tail));
    let named = is_one_of_stems(noun, COUNTED) && !(mixed && (genitive || dative))
        || !mixed && is_one_of_stems(noun, COUNTED_BUT_1900) && is_noun
        // Nobody writes of the year 1000 without a word for it: Odigrana je 1000.
        // predstava, Izašao je 1000. broj
        || value == 1000 && noun.len() > 3 && !NOT_COUNTED.contains(&noun) && !is_predicate(prev, noun) && !happened;
    one && (anniversary || number.ends_with("00") && named)
}

/// The ending of a year without its noun, the feminine of "godine" in the case
/// the word before it asks for: klub je 1995. osnovan devedeset pete, u 1995. je
/// petoj, za 1995. planira petu (ISSUES.md I-144). "" behind what has a number
/// of its own (u članku 1244. stoji). `several` years or seasons share the word:
/// tijekom sezona 2021./22. i 2022./23.
fn year_ending(t: Text, start: usize, end: usize, several: bool) -> &'static str {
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
        "godina" | "sezona" => {
            let before = latin(&t.prev_word(prev_raw.begin).word);
            // (Godina 2015. i 2016. bile su teške)
            let several = several && !before.is_empty();
            if several || WITH_GENITIVE.contains(&before.as_str()) || before.ends_with("ih") { "e" } else { "a" }
        }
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
    const DAYS: &[&str] = &[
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
    let governed = WITH_GENITIVE.contains(&prev) && !WITH_INSTRUMENTAL.contains(&prev);
    if PHASES.contains(&prev) || DAYS.contains(&prev) || governed {
        if feminine { "e" } else { "og" }
    } else if !month && ["u", "o", "po", "pri"].contains(&prev) {
        if feminine { "oj" } else { "om" }
    } else {
        ""
    }
}

/// Whether the number at `i`, written without a period before a comma, is the first of
/// the ordinals behind it, whose noun stands at `after`: u 3, 4. i 5. razredu. Not the
/// number of the word before it, the end of a range or of a score: Šubićeva 2, 3. i
/// 4. ožujka; od 8 do 16, 24. i 31. prosinca; 1:1, 3. i 4. utakmica.
fn is_first_of_list(t: Text, i: usize, after: usize) -> bool {
    #[rustfmt::skip]
    const COUNTED: &[&str] = &[
        "razred", "kol", "mjest", "mest", "skupin", "grup", "kategorij", "semestar", "semestr", "stoljeć", "stoleć",
        "vijek", "vek", "ciklus", "smjen", "smen", "red", "stupanj", "stupnj", "stepen", "minut", "dan", "tjedan",
        "tjedn", "nedjelj", "nedelj", "sedmic", "sat", "mjesec", "mesec",
    ];
    #[rustfmt::skip]
    const HALLS: &[&str] = &["dvoran", "sal", "hal", "učionic", "paviljon", "kin", "terminal", "peron", "ulaz", "formul"];
    if i > 0 && !matches!(t.at(i - 1), b' ' | b'\t' | b'\n' | b'(') {
        return false;
    }
    let before = t.prev_word(i);
    let (prev, capital) = latin_word(&before.word);
    let prev = prev.as_str();
    // Na osnovu čl. 5, 6. i 7. Zakona
    if prev.is_empty() && numbered_label(t, i).is_some_and(|label| label.abbreviated) {
        return true;
    }
    if prev.is_empty() {
        let mark = if before.end > 0 { t.at(before.end - 1) } else { 0 };
        return !matches!(mark, b':' | b'-' | b'/' | b'+' | b'.');
    }
    if prev == "do"
        || is_one_of_stems(prev, HALLS)
        || [LABELS, NUMBERED_NAMES].iter().any(|words| words.contains(&prev))
    {
        return false;
    }
    let at_head = t.opens_clause(before.ahead);
    let noun = counted_word(t, after);
    // (U stavovima 1, 2. i 3. ovog člana)
    let is_label = label(prev).is_some();
    let is_class = is_one_of_stems(&noun, COUNTED) && at_head;
    let cases = [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL, &["i", "kroz", "uz"]];
    is_class || is_label || !(capital || before.capital) || cases.iter().any(|words| words.contains(&prev))
}

/// Ordinals that commas and slashes join, in words, and the end of what they
/// take: prvi, drugi i treći razred, školske godine dvije tisuće dvadeset treće
/// (a short pause) dvije tisuće dvadeset četvrte. Nothing where nothing is
/// counted.
fn chain_words(r: &NumberReader, t: Text, i: usize, chain: &OrdinalChain) -> Option<(String, usize)> {
    if chain.plain && !is_first_of_list(t, i, chain.end + usize::from(chain.dotted)) {
        return None;
    }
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
    let prev = latin(&t.prev_word(i).word);
    let several = chain.links.iter().any(|link| *link != ChainLink::Slash);
    // (Rukometna 2019./20. sezona)
    let counted = is_counted_year(&prev, chain.numbers[0], &noun) || !several && noun.starts_with("sezon");
    let of_label = label_ending(t, i, after, true).filter(|_| !chain.years || is_article(chain.numbers[0]));
    let ending = if let Some(ending) = of_label {
        ending
    } else if chain.years && !(goes_on && counted) {
        year_ending(t, i, chain.end, several)
    } else if goes_on {
        ordinal_ending(t, i, after, &chain.numbers, &noun)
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
    let silent = goes_on || law_follows(t, i, after) || chain.dotted && ordinal_period(t, i, after) == Some(true);
    Some((words, if silent { after } else { chain.end }))
}

/// The left number of a range with a decimal and the "do" behind it, and where
/// the right one begins, which the loop reads: nula zarez pet do jedan ml. A
/// whole number is read with the noun, which a decimal has in the genitive
/// singular: jedna do jedan zarez pet godine, nula zarez pet do jedne žlice.
fn decimal_range(r: &NumberReader, t: Text, i: usize, range: &DecimalRange, prev_raw: &Prev) -> (String, usize) {
    let end = range.right.end;
    let next = t.next_word(end);
    let noun = if next.lowercase && next.begin > end { latin(next.word) } else { String::new() };
    let fractional = |number: &Decimal, fraction: &str| {
        if number.comma {
            decimal(r, number.whole, fraction)
        } else {
            r.number_to_words(number.whole) + r.separator_words(b'.') + &r.digit_group_to_words(fraction)
        }
    };
    let mut words = r.number_to_words(range.left.whole);
    if let Some(fraction) = range.left.fraction {
        words = fractional(&range.left, fraction);
    } else {
        agree(t, i, end, &mut words);
        // (as after 2: the genitive singular of the noun. A noun in -u has the
        // case of the left number: za 1-1,5 godinu, ISSUES.md I-166)
        if !noun.ends_with('u') {
            let governor = governing(t, prev_raw, &latin(&prev_raw.word)).0;
            one_of_range(&mut words, "2", &governor, object_before(t, i), &noun);
        }
    }
    words += &Link::Dash.join();
    if range.right.fraction.is_none() && !noun.is_empty() {
        let mut right = r.number_to_words(range.right.whole);
        agree(t, i, end, &mut right);
        return (words + &right, end);
    }
    // (Slike 5.10–5.12. prikazuju: the second is no date either)
    if let Some(fraction) = range.right.fraction.filter(|_| t.date_at(range.right_begin)) {
        let silent = usize::from(t.at(end) == b'.' && t.next_word(end + 1).lowercase);
        return (words + &fractional(&range.right, fraction), end + silent);
    }
    (words, range.right_begin)
}

/// A unit's sign at or after `pos` (spaces allowed), with its noun.
fn unit_at(t: Text, pos: usize) -> Option<UnitAt> {
    t.unit_at(pos, &UNITS, CELSIUS)
}

/// The combining stem of a compound with a number (jednosobni, dvogodišnji,
/// trogodišnja, četverosobni, petodnevni, desetogodišnjica,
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
        // tisućugodišnji, hiljadugodišnjica (ISSUES.md I-250)
        "tisuću" | "tisuće" | "tisuća" => "tisuću".to_owned(),
        "hiljadu" | "hiljade" | "hiljada" => "hiljadu".to_owned(),
        _ => format!("{last}o"),
    };
    format!("{}{stem}", &cardinal[..token]).replace(' ', "")
}

/// The compound of a number and the word written on to it by a hyphen: petnaestogodišnjak.
/// The o that joins the two is the stem's, also where it is written: 15-ogodišnjak (ISSUES.md
/// I-233); not one of the word's own, 3-osovinski.
fn compound(cardinal: &str, word: &str) -> String {
    const SECOND_PARTS: [&str; 11] =
        ["godišnj", "dnevn", "mjesečn", "mesečn", "satn", "minutn", "tjedn", "sedmičn", "član", "struk", "katn"];
    let joined = word.strip_prefix('o').filter(|rest| SECOND_PARTS.iter().any(|part| rest.starts_with(part)));
    compound_stem(cardinal) + joined.unwrap_or(word)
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
    let of_label = label_ending(t, start, after, false).filter(|_| !is_year(number) || is_article(number));
    let ending = if let Some(ending) = of_label.or_else(|| part_ending(t, &prev, after)) {
        ending
    } else if is_year(number) && !is_counted_year(&prev, number, &noun) {
        // (Sezona 2023/2024. je počela, u sezoni 2023/2024.)
        year_ending(t, season_begin(t, start, end).unwrap_or(start), end, false)
    } else if let Some(season) = season_begin(t, start, end).filter(|_| !noun.starts_with("godin")) {
        // Sezona 2020/21. počela je, u sezoni 2020/21. igrao je (ISSUES.md I-164)
        if noun.starts_with("sezon") {
            ordinal_ending(t, start, after, &[number], &noun)
        } else {
            year_ending(t, season, end, false)
        }
    } else if let Some(shared) = t.shared_noun(after, JOINING) {
        shared_ending(&prev, &latin(shared))
    } else if let Some(shared) = t.noun_of_next(after, &["na", "u"]) {
        // s 24. na 25. prosinca, iz 2. u 3. razred, s 1. na 2. kat (ISSUES.md I-182)
        let shared = latin(shared);
        let feminine = shared.ends_with('u') && !shared.ends_with("estu")
            || is_feminine_i(&shared)
            || feminine_a_ending(&shared).is_some();
        match prev.as_str() {
            // (na prijelazu 19. u 20. stoljeće)
            "s" | "sa" | "iz" | "od" | "prijelazu" | "prijelaza" | "prijelaz" | "prelazu" | "prelaza" | "prelaz" => {
                if feminine {
                    "e"
                } else {
                    "og"
                }
            }
            _ => ordinal_ending(t, start, after, &[number], &noun),
        }
    } else if let Some(phrase) = ranking_end(t, after) {
        ranked_ending(t, start, phrase, number)
    } else {
        ordinal_ending(t, start, after, &[number], &noun)
    };
    if ending.is_empty() { String::new() } else { ordinal(r, number, ending) }
}

/// Where the phrase ends that says by what the ordinal ranks, right behind its period:
/// 3. po veličini grad, 2. po redu, 4. po broju stanovnika (ISSUES.md I-184).
fn ranking_end(t: Text, after: usize) -> Option<usize> {
    #[rustfmt::skip]
    const RANKINGS: &[&str] = &[
        "redu", "veličini", "visini", "dužini", "duljini", "širini", "dubini", "težini", "brzini", "snazi", "jačini",
        "važnosti", "značaju", "značenju", "starosti", "vrijednosti", "vrednosti", "broju", "brojnosti", "površini",
        "popularnosti", "bogatstvu", "kvaliteti", "kvalitetu", "rangu", "uspješnosti", "uspešnosti", "prometu",
        "gustoći", "gustini", "zastupljenosti", "učestalosti", "frekvenciji", "cijeni", "ceni", "potrošnji",
        "proizvodnji", "izvozu", "ljepoti", "lepoti", "prihodima", "mnogoljudnosti", "kronologiji",
    ];
    let po = t.next_word(after);
    let by = t.next_word(po.end);
    if latin(po.word) != "po" || by.begin == po.end || !RANKINGS.contains(&latin(by.word).as_str()) {
        return None;
    }
    // (po broju stanovnika, po površini zemlje: what is counted or measured)
    let of = t.next_word(by.end);
    let many = ["stanovnika", "članova", "glasova", "bodova", "poena", "korisnika", "osvojenih", "postignutih"];
    let counted = latin(by.word) == "broju" && of.begin > by.end && many.contains(&latin(of.word).as_str());
    Some(if counted { of.end } else { by.end })
}

/// The ending of an ordinal before the phrase of `ranking_end()`, which ends at
/// `phrase`: that before the noun behind it (3. po veličini grad), else in agreement with
/// what is ranked (Ona je 2. po redu, Hrvatska je 3. po veličini).
fn ranked_ending(t: Text, start: usize, phrase: usize, number: &str) -> &'static str {
    // (na 12. po redu Međunarodnoj smotri)
    let next = t.next_word(phrase);
    let noun = if next.begin > phrase { latin(next.word).to_lowercase() } else { String::new() };
    // (svrstan u 12. po veličini nacionalnu ligu)
    if ["nu", "sku", "ću"].iter().any(|tail| noun.ends_with(tail)) {
        return "u";
    }
    if noun.len() > 2 && !is_predicate("", &noun) {
        let ending = ordinal_ending(t, start, phrase, &[number], &noun);
        if !ending.is_empty() {
            return ending;
        }
    }
    const COPULAS: [&str; 16] = [
        "je", "nije", "sam", "si", "se", "bila", "bilo", "biti", "bi", "će", "tek", "samo", "već", "također", "takođe",
        "ujedno",
    ];
    let mut subject = t.prev_word(start);
    for _ in 0..3 {
        match latin(&subject.word).as_str() {
            "bio" => return "i",
            "bila" => return "a",
            "bilo" => return "o",
            word if COPULAS.contains(&word) => subject = t.prev_word(subject.begin),
            _ => break,
        }
    }
    let word = latin(&subject.word).to_lowercase();
    match governed_by(&word) {
        Governed::Nominative => {}
        Governed::Genitive => return "og",
        _ => return "om",
    }
    let governed = governed_by(&latin(&t.prev_word(subject.begin).word)) != Governed::Nominative;
    // Marko, Ivo je 3. po redu
    const NAMES: [&str; 15] = [
        "ivo", "pero", "đuro", "karlo", "bruno", "dino", "jozo", "mato", "niko", "ante", "mate", "stipe", "jure",
        "hrvoje", "đorđe",
    ];
    let man = subject.capital && (word.ends_with("ko") || NAMES.contains(&word.as_str()));
    if ["to", "ovo"].contains(&word.as_str()) || governed || man || masculine_a_ending(&word).is_some() {
        return "i";
    }
    match last_digit(&word) {
        b'a' if !is_genitive_a(&word) => "a",
        b'o' | b'e' if !word.is_empty() && !is_masculine_o(&word) => "o",
        _ => "i",
    }
}

/// Where a season begins whose second year ends at `end`: 2020/21.
fn season_begin(t: Text, start: usize, end: usize) -> Option<usize> {
    let mark = if start > 2 && dash_at(t, start - 3) { 3 } else { 1 };
    let first_end = start.checked_sub(mark)?;
    let begin = first_end.checked_sub(4)?;
    let first = t.str(begin, first_end);
    let second = group_value(t.str(start, end));
    let next = group_value(first) + 1;
    let follows = is_year(first) && if end - start == 2 { next % 100 == second } else { next == second };
    let joined = mark == 3 || matches!(t.at(first_end), b'/' | b'-');
    (matches!(end - start, 2 | 4) && joined && t.digits_end(begin) == first_end && follows)
        .then_some(begin)
        .filter(|&begin| begin == 0 || !t.is_word(begin - 1))
}

/// Whether a number of four digits behind a label is one of an article and no
/// year: članak 1045. Zakona o obveznim odnosima.
fn is_article(number: &str) -> bool {
    group_value(number) < 1800
}

/// A number with a unit's sign: jedan euro, dva eura, pet eura, dvadeset jedan
/// euro, dvadeset dva eura, jedan stupanj, tri stupnja, pet stupnjeva Celzija,
/// jedan posto; the decimal takes the genitive singular. One of them is in the case of
/// the preposition `prev` before it: od jednog eura, s jednim eurom, do dvadeset jednog
/// eura (ISSUES.md I-183); not jedan posto, which has none.
pub(crate) fn count(r: &NumberReader, digits: &str, unit: &Unit, scale: &str, prev: &str) -> String {
    let clean = strip_zeros(digits).as_bytes();
    let teen = clean.iter().rev().nth(1) == Some(&b'1');
    let form = match clean.last() {
        Some(b'1') if !teen => unit.singular,
        Some(b'2'..=b'4') if !teen => unit.dual,
        _ => unit.genitive_plural,
    };
    let mut words = r.number_to_words(digits);
    let token = last_token(&words);
    let form = match governed_by(prev) {
        case if &words[token..] == "jedan" && !unit.dative_singular.is_empty() => {
            say(&mut words, token, one_of_unit(case, false));
            match case {
                Governed::Genitive => unit.genitive_singular,
                Governed::Locative => unit.dative_singular,
                Governed::Instrumental => unit.instrumental_singular,
                _ => form,
            }
        }
        _ => form,
    };
    format!("{words} {form}{scale}")
}

/// The 1 of a range in the case of its preposition, where the sign of a unit follows the
/// range: od jednog do dva eura (ISSUES.md I-212). Posto has no cases: od jedan do dva posto.
fn one_before_sign(words: &mut String, unit: &Unit, governor: &str) {
    let token = last_token(words);
    if &words[token..] == "jedan" && !unit.dative_singular.is_empty() {
        say(words, token, one_of_unit(governed_by(governor), false));
    }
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
    if &words[token..] == "jedan"
        && let Some((right, right_end)) = range_in_words(t, start, end)
    {
        agree(t, start, right_end, words);
        let prev = t.prev_word(start);
        let governor = governing(t, &prev, &latin(&prev.word)).0;
        if let Some((unit, _, _)) = unit_at(t, right_end) {
            return one_before_sign(words, unit, &governor);
        }
        let noun = noun_of(t, &counted_behind(t, right_end));
        return one_of_range(words, right, &governor, object_before(t, start), &noun);
    }
    let digit = match &words[token..] {
        "jedan" => 1,
        "dva" => 2,
        _ => return,
    };
    if let Some(form) = agreeing_form(t, start, end, digit) {
        say(words, token, form);
    }
}

/// The second number of a range written with a word, and its end, where both
/// count one noun: 1 do 2 godine, 1 ili 2 tablete, između 1 i 2 godine. Not the
/// hours: od 1 do 3 sata.
fn range_in_words<'a>(t: Text<'a>, start: usize, end: usize) -> Option<(&'a str, usize)> {
    let link = t.next_word(end);
    let before = latin(&t.prev_word(start).word);
    let joins = match latin(link.word).as_str() {
        "do" | "ili" => true,
        "i" => before == "između",
        _ => false,
    };
    let right = t.skip_spaces(link.end);
    let right_end = t.digits_end(right);
    let next = t.next_word(right_end);
    let noun = latin(next.word);
    let hours = noun.starts_with("sat") && ["od", "do", "između", "u"].contains(&before.as_str());
    // od 1 do 2 €, od 1 do 2 kn, od 1 do 2min (ISSUES.md I-212), but not od 1 do 2 h
    let unit = noun.to_ascii_lowercase();
    let abbreviated = unit != "h"
        && [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| units.contains(&unit.as_str()))
        && !is_preposition_s(t, &next);
    let counted = next.lowercase && next.begin > right_end && !NOT_COUNTED.contains(&noun.as_str()) && noun.len() > 2;
    (joins && link.begin > end && right > link.end && right_end > right)
        .then_some((t.str(right, right_end), right_end))
        .filter(|_| !hours && (counted || abbreviated || unit_at(t, right_end).is_some()))
}

/// Whether a number names the word before it: broja 1, Članka 301, u razredu 1.
fn is_numbered(word: &str) -> bool {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "broj", "linij", "razred", "razin", "grup", "skupin", "faz", "stran", "stranic", "kanal", "kategorij", "tip",
        "dvoran", "terminal", "sezon", "epizod", "program", "zon", "lig", "klas", "stupnj", "stepen", "rezolucij",
    ];
    LABELS.contains(&word) || is_one_of_stems(word, DECIMAL_LABELS) || is_one_of_stems(word, STEMS)
}

/// Whether what stands behind an abbreviation is known to be a feminine or a neuter noun: 1 SMS
/// poruka, 1 PDF izdanje; not 1 SMS košta, 1 video tjedno.
fn is_known_noun(word: &str) -> bool {
    const TAILS: [&str; 7] = ["ica", "ija", "uka", "oteka", "ina", "anka", "ična"];
    // (1 audio staza, 2 video igre: what such a word stands before)
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "staza", "veza", "igra", "lampa", "forma", "usluga", "baza", "platforma", "stavka", "oprema", "analiza",
        "naredba", "antena", "šifra", "pretplata", "anketa", "žica", "bomba", "pauza", "scena", "tabla", "tastatura",
        "pretraga", "podrška", "proba", "šema", "shema", "uputa", "zabilješka", "bilješka", "beleška", "najava",
        "zamjena", "zamena", "nadogradnja", "dopuna", "firma", "tvrtka", "ekipa", "prodaja", "vježba", "vežba",
        "biblioteka", "arhiva", "škola", "nagrada", "zabava", "potvrda", "ponuda",
    ];
    let stem = ["a", "e", "u", "om", "oj"].iter().find_map(|tail| word.strip_suffix(tail)).unwrap_or(word);
    let nominative = format!("{stem}a");
    let nominative = nominative.as_str();
    let neuter = word.ends_with('e') && is_neuter_e(word) || ["mjesto", "mesto", "pismo"].contains(&word);
    neuter
        || is_feminine_i(word)
        || feminine_a_ending(word).is_some()
        || [FEMININE_IN_A, FEMININE_GENITIVE_PLURAL, NOUNS].iter().any(|words| words.contains(&nominative))
        || TAILS.iter().any(|tail| nominative.ends_with(tail))
}

/// What the number that ends at `end` counts, past the adverbs before an adjective: 1 teško
/// ozlijeđena osoba, 2 malo veće kuće (ISSUES.md I-244), and past what only describes the noun:
/// 2 SMS poruke (I-280). The word right behind the number where that is none of them, or where
/// nothing counted follows it (1 malo kasnije).
fn counted_behind(t: Text<'_>, end: usize) -> Next<'_> {
    #[rustfmt::skip]
    const ADVERBS: &[&str] = &[
        "teško", "teže", "lakše", "lako", "vrlo", "jako", "potpuno", "sasvim", "skroz", "malo", "nešto", "manje",
        "izuzetno", "iznimno", "posebno", "naročito", "osobito", "relativno", "razmjerno", "znatno", "prilično",
        "dosta", "djelomično", "delimično", "smrtno", "kritično", "ozbiljno", "životno", "tjelesno", "telesno",
        "visoko", "dobro", "loše", "slabo", "novo", "nedavno", "sitno", "krupno", "grubo", "fino", "tanko", "srednje",
        "svježe", "sveže", "ekstremno", "gotovo", "skoro",
        // (ISSUES.md I-280)
        "veoma", "trenutno", "prethodno", "ručno", "slučajno", "automatski", "jednako", "posve", "izrazito",
        "privremeno", "trajno",
    ];
    #[rustfmt::skip]
    const LATER: &[&str] = &[
        "kasnije", "ranije", "bolje", "lošije", "gore", "češće", "rjeđe", "ređe", "brže", "sporije", "bliže", "dalje",
        "niže", "duže", "dulje", "kraće", "poslije", "posle", "prije", "teže", "lakše", "često", "rijetko", "retko",
        "brzo", "sporo", "dugo", "kratko", "daleko", "blizu", "rano", "kasno", "jače", "tiše", "glasnije", "svjetlije",
        "svetlije", "toplije", "hladnije", "jednostavnije",
    ];
    // (1 potpuno nov stan)
    const SHORT: [&str; 9] = ["nov", "lep", "jak", "lak", "pun", "mek", "tih", "suh", "zao"];
    let first = t.whole_compound(t.next_word(end));
    let mut counted = t.whole_compound(t.next_word(end));
    for _ in 0..3 {
        let adverb = counted.lowercase && ADVERBS.contains(&latin(counted.word).as_str());
        // (sa ćelijom 1 NIJE dalo)
        let modifier = || {
            let word = latin(counted.word).to_lowercase();
            t.is_modifier(&counted) && !is_measured(t, counted.begin) && !NOT_COUNTED.contains(&word.as_str())
        };
        let modifier = !adverb && modifier();
        if first.begin == end || !(adverb || modifier) {
            return counted;
        }
        let behind = t.whole_compound(t.next_word(counted.end));
        let word = latin(behind.word);
        let word = word.as_str();
        let adverb = ADVERBS.contains(&word);
        let short = word.len() < 4 && !SHORT.contains(&word);
        // (1 SMS košta, 1 video tjedno; ISSUES.md I-280)
        let unknown = modifier && !is_known_noun(word);
        let no_noun = short || unknown || LATER.contains(&word) || NOT_COUNTED.contains(&word) || is_verb(word);
        if !behind.lowercase || behind.begin == counted.end || no_noun && !adverb {
            return first;
        }
        counted = behind;
    }
    first
}

/// Whether the word `next` behind a number is the convertible mark of Bosnia and Herzegovina,
/// a feminine noun: 2 KM (ISSUES.md I-246); not kilometres in a line of capitals (2 KM OD
/// GRADA, 120 KM/H).
fn is_mark(t: Text, next: &Next) -> bool {
    let behind = t.next_word(next.end).word;
    let capitals = behind.chars().count() > 1 && behind.chars().all(char::is_uppercase);
    ["KM", "КМ"].contains(&next.word) && !capitals && t.at(next.end) != b'/'
}

/// The noun `next` behind a number, for `one_of_range()`: the mark as a feminine unit.
fn noun_of(t: Text, next: &Next) -> String {
    if is_mark(t, next) { "kn".to_owned() } else { latin(next.word) }
}

fn agreeing_form(t: Text, start: usize, end: usize, digit: u8) -> Option<&'static str> {
    // (behind a digit it is the rest of 02, 001)
    let written_on = start > 0 && !t.is_digit(start - 1) && t.is_written_on(start) && !t.is_multiplied(start);
    if written_on || start > 0 && t.at(start - 1) == b'-' || t.is_denominator(start) {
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

    let mut next_raw = counted_behind(t, end);
    if next_raw.word.is_empty() || next_raw.word.bytes().any(|b| b.is_ascii_digit()) {
        return None;
    }
    // POGINULE 2 OSOBE, 1 OSOBA OZLIJEĐENA: in a text of capitals they say nothing of a name
    // (ISSUES.md I-280); not 2 GB MEMORIJE
    // (ZA 2 OSOBE: two letters are enough beside it, but not the one of U 1 HDMI)
    let capitals = |word: &str| word.chars().count() > 1 && word.chars().all(char::is_uppercase);
    let beside = [t.str(prev_raw.begin, prev_raw.end), t.next_word(next_raw.end).word];
    // (not 1 SLO ROGELJ, the code of a country)
    let whole_word = next_raw.word.chars().count() > 3 || next_raw.word == "NOĆ";
    let of_capitals = whole_word && capitals(next_raw.word) && next_raw.begin > end && beside.into_iter().any(capitals);
    let lowered = of_capitals.then(|| next_raw.word.to_lowercase());
    // KORAK 2 ODABERITE, PRILOG 1 TABLICA: the labels too; HRT 1 VIJESTI
    let small_prev = prev.to_lowercase();
    let prev = if of_capitals { small_prev.as_str() } else { prev };
    let abbreviation = prev.len() > 1 && !prev.contains(['a', 'e', 'i', 'o', 'u']);
    if of_capitals && (LABELS.contains(&prev) || abbreviation) {
        return None;
    }
    if let Some(word) = &lowered {
        next_raw.lowercase = !is_measured(t, end);
        next_raw.word = word;
    }
    let next = latin(next_raw.word);
    let next = next.as_str();
    // (1 MS Word dokument: a name, no milliseconds)
    let is_unit = |unit: &str, units: &[&str]| unit != "MS" && units.contains(&unit.to_ascii_lowercase().as_str());
    // Of what is written on to the number only a unit is counted: 2min, 1kg, not 25a, nor
    // the s of a name (iPhone 2s; ISSUES.md I-209)
    if next_raw.begin == end {
        let unit = [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| is_unit(next_raw.word, units));
        let name = next.len() == 1 && (!next_raw.lowercase || prev_raw.word.chars().any(char::is_uppercase));
        if !unit || name {
            return None;
        }
    }
    // The next label with its own number: u sezoni 1 epizodi 5
    let is_label = |word: &str| {
        [LABELS, NUMBERED_NAMES].iter().any(|words| words.contains(&word))
            || is_one_of_stems(word, &["sezon", "epizod", "scen"])
    };
    if t.is_digit(t.skip_spaces(next_raw.end)) && is_label(prev) && is_label(next) {
        return None;
    }
    // (Od 10 žena samo 1 došla je)
    const ONE_OF_THEM: [&str; 7] = ["samo", "još", "tek", "a", "i", "ili", "barem"];
    if digit == 1 && next.ends_with("la") && is_verb(next) && ONE_OF_THEM.contains(&prev) {
        return Some("jedna");
    }
    // A capital: a name of either gender (2 Hrvata), unless a unit (MB)
    if !next_raw.lowercase
        && !next.is_empty()
        && !is_unit(next_raw.word, MASCULINE_UNITS)
        && !is_unit(next_raw.word, FEMININE_UNITS)
        && !is_mark(t, &next_raw)
    {
        return None;
    }
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));

    // Soba za 2 s doručkom, 2:1 s 10 igrača: nothing counted
    if is_preposition_s(t, &next_raw) {
        return None;
    }
    if digit == 1 && MOTHER_AND_DAUGHTER.contains(&next) {
        return Some("jedna");
    }
    let (governor, joined) = governing(t, &prev_raw, prev);
    let of_unit = |feminine| match governed_by(&governor) {
        // (u 9 sati i 31 min)
        Governed::Locative if joined => one_of_unit(Governed::Nominative, feminine),
        // (Traje 1 min, Košta 1 kn)
        Governed::Nominative if object_before(t, start) != Object::Nothing => {
            one_of_unit(Governed::Accusative, feminine)
        }
        case => one_of_unit(case, feminine),
    };
    // 2 i pol godine, 1 i pol tableta: the noun behind the half, which a masculine or a
    // neuter one follows in the genitive (1 i pol sata; ISSUES.md I-210)
    if next == "i" {
        let half_raw = t.next_word(next_raw.end);
        let noun_raw = t.next_word(half_raw.end);
        let (half, noun) = (latin(half_raw.word), latin(noun_raw.word));
        let (half, noun) = (half.as_str(), noun.as_str());
        if !["pol", "po", "pola", "četvrt"].contains(&half) || !noun_raw.lowercase || noun_raw.begin == half_raw.end {
            return None;
        }
        let unit = is_unit(noun, FEMININE_UNITS) && !is_unit(noun, MASCULINE_UNITS) && !is_preposition_s(t, &noun_raw);
        let feminine = noun.len() > 2
            && !NOT_COUNTED.contains(&noun)
            && match last_digit(noun) {
                b'e' => !is_neuter_e(noun) && !MASCULINE_E.contains(&noun),
                b'i' => half != "po" && is_feminine_i(noun),
                b'a' => digit == 1 && is_feminine_in_a(noun) && !AMBIGUOUS_IN_A.contains(&noun),
                b'u' => digit == 1 && governed_by(&governor) != Governed::Locative,
                _ => false,
            };
        return (unit || feminine).then(|| match (digit, last_digit(noun)) {
            (2, _) => TWO_FEMININE,
            (_, b'u') => "jednu",
            _ => of_unit(true),
        });
    }
    if is_mark(t, &next_raw) {
        return Some(if digit == 1 { of_unit(true) } else { TWO_FEMININE }); // jedna KM, dvije KM
    }
    if is_unit(next, MASCULINE_UNITS) {
        // jedan kg, dva h; od jednog kg, but the units in words, and the hour: do 1 h,
        // od 21 h
        const WORDS: [&str; 7] = ["bar", "bit", "bajt", "dinar", "cent", "tisuću", "hiljadu"];
        let hour = next == "h" && (["u", "do", "s", "sa"].contains(&prev) || t.str(start, end) != "1");
        return (digit == 1 && !(WORDS.contains(&next) || hour)).then(|| of_unit(false));
    }
    if is_unit(next, FEMININE_UNITS) {
        return Some(if digit == 1 { of_unit(true) } else { TWO_FEMININE }); // jedna min, dvije kn
    }
    // Vidi na 1 oko, but u 1 oko podneva
    if digit == 1 && next == "oko" && !WITH_LOCATIVE.contains(&prev) {
        let behind = t.next_word(next_raw.end);
        let governs = t.is_digit(behind.begin) || behind.lowercase && !NOT_COUNTED.contains(&behind.word);
        return (!governs || is_verb(&latin(behind.word))).then_some("jedno");
    }
    // (na 1 listi, u 1 varijanti: no infinitive follows a preposition)
    let infinitive = is_infinitive(next) && !WITH_LOCATIVE.contains(&prev);
    if next.len() < 3 || NOT_COUNTED.contains(&next) || infinitive || is_predicate(prev, next) {
        return None;
    }
    // Behind a name only what is nearly always counted there: Ekran 1 minutu ostaje
    // uključen, igrač 2 godine nije igrao; not epizoda 2 serije, terminal 2 zračne
    // luke, igrač 2 bolje igra (ISSUES.md I-160). Na primjer 1 jabuka is no name
    // (Svaka osoba 2 karte, Naš tim 2 pobjede)
    #[rustfmt::skip]
    const DETERMINERS: &[&str] = &[
        "svaki", "svaka", "naš", "naša", "vaš", "vaša", "taj", "ta", "ovaj", "ova", "moj", "moja", "isti", "ista",
        "koji", "koja", "jedan", "jedna",
    ];
    let before_name = latin(&t.prev_word(prev_raw.begin).word).to_lowercase();
    let no_name = DETERMINERS.contains(&before_name.as_str()) || prev.starts_with("prim") && before_name == "na";
    if NUMBERED_NAMES.contains(&prev) && !no_name {
        const TIMES: [&str; 11] =
            ["godin", "minut", "sekund", "sedmic", "nedjelj", "nedelj", "utakmic", "sezon", "vožnj", "pobjed", "pobed"];
        let ending = TIMES.iter().find_map(|stem| next.strip_prefix(stem));
        let counted = match digit {
            1 => matches!(ending, Some("a" | "u")) || ["noć", "večer"].contains(&next),
            _ => ending == Some("e") || ["noći", "večeri"].contains(&next),
        };
        if !counted {
            return None;
        }
    }

    // broja 1 svjetskog tenisa, linije 1 gradskog prijevoza, iz Formule 1 sljedećeg vikenda: the
    // number of the word before it
    let named = is_numbered(prev) || prev_raw.capital && !t.opens_clause(prev_raw.ahead);
    // The preposition before a word of degree: prije otprilike 1 minute
    let (governing, across) = governing(t, &prev_raw, prev);
    let prev = governing.as_str();
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    let genitive = WITH_GENITIVE.contains(&prev) && !instrumental;
    let locative = WITH_LOCATIVE.contains(&prev) || WITH_DATIVE.contains(&prev);
    let tail = last_digit(next);
    let feminine_i = is_feminine_i(next);
    // jedan kolega, bez jednog kolege, dva kolege
    if let Some(ending) = masculine_a_ending(next) {
        return match ending {
            _ if digit == 2 => None,
            "e" | "u" => Some("jednog"),
            "i" => Some("jednom"),
            "om" => Some("jednim"),
            _ => None,
        };
    }
    // The number 1 itself, not 21, nor the last group of a longer one or of a range
    let one_alone = t.str(start, end) == "1" && !(start > 0 && t.is_digit(start - 1));
    // Imamo 1 učenika, Vidim 21 učenika: the accusative of a person is its genitive, and
    // behind 1 alone it is no other form. 21 učenika with no verb before it is the plural
    // that many write there, for 21 učenik (ISSUES.md I-214)
    let whole = t.digits_end(start) == end;
    if digit == 1 && whole && !locative && !instrumental && is_animate(next) && !is_animate_plural(next) {
        let ambiguous = ["mačka", "susjeda", "suseda"].contains(&next);
        if !ambiguous && (one_alone || genitive || object_before(t, start) == Object::Counted) {
            return Some("jednog");
        }
    }
    // (1 zima, 1 klima; 21 tima)
    match own_ending(next) {
        Some("a") if digit == 1 && !(genitive || instrumental) => return Some("jedna"),
        // (naziv 1 programa)
        Some("og") if digit == 1 => return (genitive || one_alone && !locative).then_some("jednog"),
        _ => {}
    }

    if digit == 2 {
        // Feminine before -e and the feminine i-stems (dvije kuće, dvije
        // noći), dva otherwise (dva stola, dva sela, dva dana)
        return (tail == b'e' || (tail == b'i' && feminine_i)).then_some(TWO_FEMININE);
    }
    // 21 sekundi, od 21 torbi: the genitive plural, which looks like the dative
    // (ISSUES.md I-207)
    let plural_i = ["sekundi", "milijardi"].contains(&next) || tail == b'i' && FEMININE_GENITIVE_PLURAL.contains(&next);
    if plural_i && !one_alone && !locative {
        return Some(match governed_by(prev) {
            Governed::Genitive | Governed::Instrumental => "jedne",
            Governed::Accusative => "jednu",
            _ => "jedna",
        });
    }
    // A feminine a-stem by its stem, whatever the preposition: jedne minute,
    // jednom minutom, jednoj minuti, za jednu minutu
    match feminine_a_ending(next) {
        Some("e") => return Some("jedne"),
        Some("om") => return Some("jednom"),
        // (31 milijardi: the genitive plural)
        Some("i") if locative || next != "milijardi" => return Some("jednoj"),
        Some("u") => return Some("jednu"),
        _ => {}
    }
    // u 1 velikoj sobi, na 1 drugom uređaju, od 1 velikog stola, s 1 dobrom prijateljicom, 1
    // klikom: the ending shows the case (ISSUES.md I-280); not 1 prijedlog, u 1 broj
    let ratio = start > 0 && t.at(start - 1) == b':'; // (s omjerom 1:1 snimkom)
    // (not Članka 301 kaznenog zakona, broja 1 svjetskog tenisa)
    let counts =
        genitive || locative || instrumental || one_alone && !named || object_before(t, start) == Object::Counted;
    let behind = t.next_word(next_raw.end);
    let noun = if behind.lowercase && behind.word.len() > 2 { latin(behind.word) } else { String::new() };
    if !ratio && counts && own_ending(next).is_none() && next.len() > 4 {
        if ends(&["og", "eg"]) {
            return Some("jednog");
        } else if ends(&["oj"]) && (locative || noun.ends_with('i')) {
            return Some("jednoj");
        } else if ends(&["im"]) {
            return Some("jednim");
        } else if ends(&["om", "em"]) {
            let stem = next.strip_suffix("om");
            let feminine = is_feminine_om(next)
                || next == "stavkom"
                || noun.ends_with("om") && !NOT_COUNTED.contains(&noun.as_str())
                || stem.is_some_and(|stem| is_feminine_in_u(&format!("{stem}u")));
            // (posvećen 1 velikom ispitu; not s 1 stihom čuvaju)
            let dative = noun.ends_with('u') && !instrumental;
            return Some(if locative || dative || feminine { "jednom" } else { "jednim" });
        }
    }
    // (od 101 odluke, but also od 101 odluka: the genitive plural)
    let feminine_plural = feminine_a_ending(next) == Some("a")
        || FEMININE_GENITIVE_PLURAL.contains(&next)
        || next.len() > 5 && ends(&["ica", "uka"]);
    // (od 1 litra vode, od 1 lista: also the genitive of litar, list)
    let feminine_plural = feminine_plural && !AMBIGUOUS_IN_A.contains(&next);
    // Za 2 osobe i 1 trokrevetna soba: the subject of its own, no genitive
    // (21 učenika; the number of a range is one_of_range()'s)
    let genitive_plural = tail == b'a' && !one_alone && t.digits_end(start) == end && !is_feminine_in_a(next);
    if across && tail == b'a' && !is_genitive_a(next) && !genitive_plural {
        return Some("jedna");
    }
    Some(match tail {
        b'a' if (genitive || instrumental) && feminine_plural && !MASCULINE_GENITIVE.contains(&next) => {
            if prev == "za" { "jednu" } else { "jedne" }
        }
        b'a' if (genitive || instrumental) && !ends(&["ima"]) => "jednog", // do jednog sata, s jednog mjesta
        b'e' if genitive => "jedne",                                       // od jedne godine
        // s 1 riječju; po 1 tabletu, u 1 šalicu: no locative of a feminine noun ends so
        // (ISSUES.md I-245); u jednom satu
        b'u' if ["s", "sa"].contains(&prev) && ["ju", "ću"].iter().any(|tail| next.ends_with(tail)) => "jednom",
        b'u' if locative => {
            if ["u", "na", "po"].contains(&prev) && is_feminine_in_u(next) {
                "jednu"
            } else {
                "jednom"
            }
        }
        b'i' if locative && is_adjective_i(next) => return None, // u jedan novi sustav, na 1 kombi
        b'i' if locative => "jednoj",                            // u jednoj godini
        // s 1 medaljom, s 1 stavkom (an item of a list, not the paragraph of a law)
        _ if instrumental && (is_feminine_om(next) || next == "stavkom") => "jednom",
        _ if instrumental && ends(&["om", "em"]) => "jednim", // s jednim prijateljem
        _ if ends(&["ima"]) => "jednim",
        // Instaliranje 1 dodatka, cijena 1 sata; but 21 dana, the genitive plural
        // (the number of a range is one_of_range()'s)
        b'a' if t.digits_end(start) == end && is_genitive_a(next) => {
            // (2 u 1 proizvoda; 01 svibnja without its period)
            return (one_alone && !locative && !is_month_genitive(next)).then_some("jednog");
        }
        // (71 leptira: the genitive of a masculine noun)
        b'a' if ends(&["ira"]) && !FEMININE_IRA.contains(&next) => return None,
        b'a' if ends(&["avlja"]) => return None, // 31 poglavlja
        b'a' if genitive_plural => return None,  // 21 učenika
        // (veličina 1 segmenta, gubitak 1 resursa, but Niti 1 manžeta; ISSUES.md I-280)
        b'a' if one_alone
            && prev.len() > 3
            && !(locative || BEFORE_SUBJECT.contains(&prev) || APPROXIMATELY.contains(&prev) || prev == "niti")
            && !is_feminine_in_a(next)
            && !AMBIGUOUS_IN_A.contains(&next)
            // (1 žuta paprika, Pronađena 1 poznata mreža; Sojuz 1 pala je)
            && !(noun.ends_with('a') && is_feminine_in_a(&noun) && !is_verb(&noun))
            && !named =>
        {
            "jednog"
        }
        b'a' => "jedna",                                    // jedna kuća
        b'o' if feminine_i => "jedna",                      // jedna misao
        b'o' if !is_masculine_o(next) => "jedno",           // jedno selo; jedan auto, jedan dio
        b'e' if MASCULINE_E.contains(&next) => return None, // jedan rezime
        b'e' if is_neuter_e(next) => "jedno",               // jedno dijete
        b'e' => "jedne",                                    // jedne godine
        b'u' if MASCULINE_U.contains(&next) => return None, // jedan intervju
        b'u' if is_dative_in_u(next) => "jednom",           // jednom paru vlakova
        b'u' => "jednu",                                    // jednu kunu
        b'i' if feminine_i => "jedne",                      // jedne noći
        b'o' | b'i' => return None,
        // (za 1 noć, u 1 noć, Imam 1 kćer)
        _ if feminine_i && (locative || governed_by(prev) == Governed::Accusative) => "jednu",
        _ if feminine_i && object_before(t, start) == Object::Counted => "jednu",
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
    "magacina", "papa", "lumena", "vrganja", "gležnja", "bubnja", "tornja", "svežnja", "režnja", "plašta",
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

/// The commonest other genitives in -a of masculine and neuter nouns, which are no
/// nominative of a feminine one (hrLex and srLex 1.3; ISSUES.md I-177).
#[rustfmt::skip]
const OTHER_GENITIVE: &[&str] = &[
    "aerodroma", "akta", "alarma", "albuma", "alkohola", "amandmana", "ambasadora", "apartmana", "aprila", "artikla",
    "aspekta", "autobusa", "automata", "automobila", "autoputa", "avgusta", "aviona", "bajta", "bakra", "benda",
    "bilja", "bitcoina", "bloga", "bloka", "boda", "boga", "bola", "bombardovanja", "boravka", "braka", "brata",
    "brašna", "brenda", "broda", "broja", "cara", "centa", "centra", "certifikata", "ciklusa", "cilja", "citata",
    "creva", "crijeva", "cveća", "cvijeća", "dana", "datuma", "davanja", "decembra", "deficita", "delovanja",
    "dečaka", "dečka", "dijaloga", "dijela", "dinara", "direktorija", "direktorijuma", "diska", "dizajna",
    "djelovanja", "dječaka", "dna", "dnevnika", "dobijanja", "dodatka", "dodira", "događaja", "događanja",
    "dokumenta", "dolara", "dolaska", "doma", "doprinosa", "društva", "drveta", "dugmeta", "duha", "efekta", "ekrana",
    "elementa", "episkopa", "eura", "evra", "fajla", "fakulteta", "februara", "festivala", "filma", "filtera",
    "filtra", "finala", "financiranja", "finansiranja", "foldera", "fonda", "formiranja", "foruma", "fra", "fudbala",
    "funkcionisanja", "gasa", "generala", "gigabajta", "glasa", "glasanja", "gledanja", "glumca", "gosta", "grada",
    "gradonačelnika", "grama", "grejanja", "grijanja", "grijeha", "gubitka", "gumbića", "hotela", "hrama",
    "identiteta", "igranja", "igrača", "informisanja", "interesa", "interesovanja", "interneta", "ispita",
    "ispitivanja", "isteka", "istoka", "istraživanja", "izbora", "izbornika", "izdanja", "izdavanja", "izgleda",
    "izlaganja", "izlaska", "iznosa", "izraza", "izražaja", "izražavanja", "izveštaja", "izvoza", "jajeta", "januara",
    "jezika", "juga", "jula", "juna", "junaka", "kabineta", "kalendara", "kanala", "kandidata", "kapaciteta",
    "kapitala", "kapitalizma", "karaktera", "kata", "kilobajta", "kilograma", "kilometra", "klijenta", "klika",
    "ključa", "kluba", "kneza", "kolača", "kolovoza", "komentara", "komiteta", "kompjutera", "kompleksa", "komunizma",
    "koncepta", "koncerta", "kongresa", "konkursa", "kontakta", "kontinenta", "koraka", "korisnika", "kraja",
    "kralja", "kredita", "kretanja", "kreveta", "kriminala", "križa", "krova", "krsta", "kruga", "kruha", "kupca",
    "kursa", "kvadrata", "lajka", "laptopa", "leda", "leka", "lekara", "lidera", "lijeka", "liječnika", "lika",
    "linka", "lipnja", "listopada", "lova", "maila", "maja", "manastira", "mandata", "marketinga", "marta",
    "materijala", "meda", "megabajta", "menadžmenta", "menija", "mesa", "metala", "metra", "meča", "mikrofona",
    "milijuna", "mililitra", "miliona", "ministra", "mira", "mirisa", "miša", "mleka", "mlijeka", "mobitela",
    "modela", "modula", "momenta", "mosta", "muzeja", "nadzora", "naloga", "nameštaja", "namještaja", "napadača",
    "napajanja", "napretka", "naroda", "nasilja", "nasleđa", "naslova", "nastanka", "nastavka", "natjecanja",
    "natječaja", "natpisa", "naziva", "načelnika", "neba", "nedostatka", "nivoa", "niza", "nogometa", "nosa",
    "novembra", "noćenja", "noža", "obeležavanja", "obilježavanja", "obima", "objavljivanja", "objekta", "oblika",
    "obrasca", "obrazovanja", "obroka", "obuhvata", "obzira", "oca", "odabira", "odeljenja", "odeljka", "odgoja",
    "odjela", "odjeljka", "odlaska", "odlomka", "odlučivanja", "odmora", "odnosa", "održavanja", "odvjetnika",
    "oglasa", "okoliša", "oktobra", "okusa", "okvira", "oporavka", "organa", "organizma", "organizovanja", "osećanja",
    "osiguranja", "osijeka", "osjećaja", "osnivanja", "osoblja", "ostatka", "ostvarivanja", "otoka", "otpora",
    "otvaranja", "očekivanja", "očuvanja", "ožujka", "pacijenta", "pada", "paketa", "papira", "paragrafa",
    "parlamenta", "partnera", "pasusa", "patrijarha", "petka", "piksela", "pisanja", "pisca", "pitanja", "plana",
    "planeta", "planiranja", "plaćanja", "plesa", "plina", "poboljšanja", "podatka", "podizanja", "podrijetla",
    "podsetnika", "podsjetnika", "poduzetništva", "pogleda", "pogona", "pogotka", "pojma", "pokreta", "pokušaja",
    "policajca", "položaja", "poluvremena", "pomaka", "ponašanja", "ponedeljka", "ponedjeljka", "ponosa", "popisa",
    "porekla", "poremećaja", "poretka", "porijekla", "poroda", "porođaja", "portala", "posla", "poslanika",
    "poslovanja", "poslovnika", "posta", "postavljanja", "postojanja", "postupka", "potpisa", "potpisivanja",
    "potraživanja", "povećanja", "povratka", "povrća", "poziva", "početka", "pošiljaoca", "pošiljatelja",
    "poštovanja", "požara", "pratioca", "pratitelja", "pravilnika", "pravosuđa", "praznika", "predavanja", "predloga",
    "predmeta", "predsednika", "predsedništva", "predsjednika", "predsjedništva", "predstavljanja", "predstavnika",
    "preduzetništva", "pregleda", "preglednika", "prekida", "prenosa", "pretraživača", "preuzimanja", "prevoda",
    "prevoza", "prijatelja", "prijedloga", "prijema", "prijenosa", "prijevoda", "prijevoza", "priloga", "primanja",
    "primaoca", "primatelja", "primera", "primjera", "pritiska", "privitka", "priznanja", "problema", "procenta",
    "procesa", "procesora", "profesora", "profila", "profita", "programa", "proizvoda", "proizvođača", "projekta",
    "proleća", "proljeća", "prometa", "protesta", "protivnika", "prozora", "prvaka", "psa", "putnika", "putovanja",
    "rada", "radija", "radnika", "raspada", "rasta", "ravnatelja", "razloga", "razmaka", "razmišljanja", "razreda",
    "razuma", "razumevanja", "razumijevanja", "razvoja", "računara", "recepta", "reda", "redatelja", "referenduma",
    "regiona", "restorana", "retka", "rezultata", "rečnika", "rešavanja", "režima", "rizika", "rječnika",
    "rješavanja", "roka", "romana", "rođendana", "rujna", "sadržaja", "sajma", "sajta", "saobraćaja", "sastanka",
    "sata", "saveta", "savjeta", "saznanja", "sekretara", "sekretarijata", "seksa", "seminara", "sendviča",
    "septembra", "servera", "servisa", "seta", "severa", "sećanja", "showa", "signala", "siječnja", "simbola", "sina",
    "sindikata", "sira", "siromaštva", "sistema", "sjećanja", "slajda", "sloja", "slučaja", "smeća", "smeštaja",
    "smijeha", "smisla", "smjera", "smještaja", "sna", "snega", "snijega", "snimanja", "snimača", "softvera", "soka",
    "spavanja", "spašavanja", "spola", "sporazuma", "sporta", "sprata", "srpnja", "stadiona", "stakla", "stana",
    "standarda", "stanja", "stanovništva", "statusa", "stava", "staža", "stila", "stola", "stolca", "stožera",
    "straha", "stresa", "studenoga", "studenta", "stupca", "stupnja", "stvaralaštva", "stvaranja", "suca", "suda",
    "sudionika", "sudjelovanja", "susreta", "svemira", "svećenika", "svibnja", "svijeta", "svjetla", "taba",
    "tastera", "teksta", "telefona", "telekoma", "termina", "testa", "testiranja", "tečaja", "tima", "tiska",
    "tjedna", "tla", "trajanja", "tramvaja", "transporta", "travnja", "trenera", "treninga", "trenutka", "tretmana",
    "trga", "tribunala", "truda", "turizma", "turnira", "tužilaštva", "tužioca", "udara", "udjela", "ugla", "uglja",
    "ukusa", "ulaganja", "ulaska", "uma", "univerziteta", "unosa", "upisa", "upravljanja", "ureda", "uređaja",
    "uređivača", "uslova", "uspeha", "uspjeha", "uspostavljanja", "usvajanja", "uticaja", "utjecaja", "uvjeta",
    "uvoza", "uzorka", "uzrasta", "učesnika", "učešća", "vaspitanja", "vazduha", "veka", "vetra", "vida", "videa",
    "vikenda", "vjenčanja", "vjetra", "vlaka", "vlasnika", "vlasništva", "voditelja", "voza", "vozača", "voća",
    "vraga", "vrha", "zadatka", "zahteva", "zaključka", "zakona", "zanimanja", "zapisa", "zapovjednika",
    "zapošljavanja", "zastupnika", "zavoda", "završetka", "zdravlja", "zida", "zlata", "znaka", "znanja", "značaja",
    "zrakoplova", "zvuka", "zvučnika", "čaja", "časa", "časopisa", "čekanja", "četvrtka", "čitanja", "čitača",
    "člana", "članka", "čoveka", "čovjeka", "šampiona", "šefa", "šećera", "školovanja", "štaba", "života", "župana",
];

/// Whether a word in -a is the genitive of a masculine or a neuter noun: dodatka, sata,
/// računala. Not the nouns that have no singular, jedna vrata, nor jedna minuta.
fn is_genitive_a(word: &str) -> bool {
    const PLURAL_ONLY: [&str; 6] = ["vrata", "leđa", "usta", "pluća", "kola", "minuta"];
    // (of 100 words with one of these endings 99 or more, by their frequency)
    const TAILS: [&str; 12] =
        ["eca", "vca", "rca", "gca", "ića", "stva", "išta", "tora", "vora", "enja", "vanja", "iranja"];
    const FEMININE: [&str; 6] = ["ovca", "matora", "jesenja", "lenja", "pastva", "krivanja"];
    [MASCULINE_GENITIVE, NEUTER_GENITIVE, OTHER_GENITIVE].iter().any(|words| words.contains(&word))
        && !PLURAL_ONLY.contains(&word)
        || TAILS.iter().any(|tail| word.ends_with(tail)) && !FEMININE.contains(&word)
}

/// The endings of the nouns in -a that are the genitive of a masculine or a neuter noun
/// behind 21, 31 (21 učenika), and those of the feminine ones among them (21 kategorija):
/// the longest that fits decides. A noun with none of them is feminine.
///
/// From the forms in -a of hrLex and srLex 1.3 by their frequency; with the lists right
/// for 96 of 100, and for 491 of the 498 nouns in -a that stand behind such a number in
/// ParlaSpeech 3.0. Until 2026-12-28 every noun no list named was feminine: *dvadeset
/// jedna učenika* (ISSUES.md I-206).
#[rustfmt::skip]
const GENITIVE_TAILS: &[&str] = &[
    "aka", "ala", "anja", "ara", "ađana", "aša", "ca", "ea", "elja", "enja", "era", "eva", "fa", "grama", "ha",
    "hoda", "ida", "ila", "ira", "ića", "ja", "laska", "loga", "mana", "metra", "nga", "nika", "nuća", "oa", "oka",
    "ola", "oma", "ona", "opa", "ora", "ova", "sa", "stava", "stva", "ta", "tanka", "uma", "vlja", "voda", "zama",
    "zma", "ča", "štva",
];
#[rustfmt::skip]
const FEMININE_TAILS: &[&str] = &[
    "asta", "ciona", "daja", "ica", "ija", "lja", "nja", "nuta", "ota", "plata", "sfera", "vala", "vita", "zeta",
    "znata", "ćeva",
];
/// The nouns and adjectives in -a whose ending says the other gender: 21 karta, 21 nova
/// poruka; 21 tjedana, 21 samostana.
#[rustfmt::skip]
const FEMININE_IN_A: &[&str] = &[
    "akropola", "aleja", "alfa", "alijansa", "alineja", "ambulanta", "amfora", "amigdala", "aneurizma",
    "antanta", "antilopa", "aorta", "apneja", "apokalipsa", "apsida", "aroma", "artičoka", "aureola",
    "autocesta", "autoškola", "bajadera", "baraka", "barijera", "baronesa", "bašta", "beta", "bilanca", "bista",
    "bitanga", "blagovaona", "boa", "bogata", "bolta", "botanika", "bova", "bracera", "brineta", "brvnara",
    "bubamara", "buha", "bukovača", "bundeva", "busola", "butelja", "centrala", "cicvara", "cjepidlaka",
    "cvjetača", "četa", "čičoka", "činčila", "čista", "čitanka", "čizma", "debeljuca", "delta", "determinanta",
    "dijagonala", "disketa", "distanca", "dominanta", "doznaka", "drljača", "egida", "elipsa", "elita",
    "epopeja", "epruveta", "era", "eskadrila", "faca", "falanga", "farsa", "fiesta", "filoksera", "finesa",
    "fioka", "flauta", "flotila", "foka", "forca", "fregata", "frekvenca", "funta", "garsonijera", "gatara",
    "gerila", "gesta", "gira", "glista", "glosa", "glupača", "gnjida", "gomila", "gondola", "gora",
    "gorgonzola", "gostiona", "grimasa", "guja", "gušterača", "hala", "haranga", "harfa", "haringa",
    "harmonika", "hidrocentrala", "hiperbola", "hladnjača", "horizontala", "hosta", "hostesa", "hronika",
    "hunta", "idila", "ilovača", "incidenca", "instanca", "internacionala", "ispaša", "ispostava", "ista",
    "izmjera", "jahta", "jaka", "kadenca", "kamara", "kamila", "kantata", "kapuljača", "karaka", "karta",
    "kasa", "katedrala", "kecelja", "klarisa", "kleveta", "koala", "kobasa", "kobila", "koča", "koketa", "koma",
    "komponenta", "komunjara", "kondiloma", "konstanta", "kontesa", "koordinata", "kopča", "kora", "korida",
    "korveta", "kosa", "košara", "košuta", "krastača", "kravata", "kripta", "krizma", "krmača", "kronika",
    "kuhača", "kuja", "kulisa", "kupaona", "kupola", "kutlača", "kvaka", "lektira", "lenta", "licenca",
    "limeta", "lira", "litara", "lobanja", "lomača", "lopta", "lozovača", "lubanja", "ludara", "mačeta",
    "maćeha", "magistrala", "maketa", "mala", "mandala", "manga", "manja", "margarita", "marioneta", "masa",
    "matera", "matineja", "matrona", "medresa", "meštanka", "metafora", "metropola", "mještanka", "mlaka",
    "mlekara", "močvara", "moneta", "muha", "musaka", "namera", "namjera", "naoblaka", "naprtnjača", "naranča",
    "navlaka", "naznaka", "nekropola", "nevesta", "nevjera", "nevjesta", "nijansa", "nimfa", "normala", "nova",
    "obnova", "oboa", "obustava", "odiseja", "odora", "odšteta", "oluja", "omča", "onomatopeja", "opereta",
    "orbita", "orhideja", "osa", "ostava", "ovca", "overa", "ovjera", "ovrha", "palamida", "palata", "paleta",
    "panceta", "pantera", "papuča", "parabola", "paralaksa", "parola", "pašta", "pašteta", "patrola",
    "pepeljara", "peraja", "pergola", "persona", "perunika", "peščara", "peta", "pila", "pinceta", "pinta",
    "pirueta", "pista", "pivara", "pivovara", "pjaca", "playlista", "plahta", "plaketa", "plamenjača",
    "planika", "plata", "plinara", "ploha", "poanta", "podloga", "podstava", "podvrsta", "poenta", "pogača",
    "pojata", "poliklinika", "polusezona", "ponta", "popara", "pora", "poseta", "posezona", "posjeta",
    "postaja", "postava", "postelja", "posveta", "potkova", "potpora", "povelja", "pozlata", "prabaka",
    "praksa", "prašuma", "preča", "predsezona", "pregača", "preinaka", "premisa", "premjera", "prepona",
    "presvlaka", "pretpremijera", "prevlaka", "primadona", "primesa", "primjesa", "prinova", "priprata",
    "prizma", "pronevera", "pronevjera", "psiha", "puma", "pustara", "pušiona", "putanja", "radiopostaja",
    "rakita", "rasa", "rastava", "rasveta", "rasvjeta", "referenca", "regata", "renta", "rezonanca",
    "rezultanta", "rivera", "rivijera", "rola", "roleta", "romanca", "romansa", "rožnjača", "rubeola", "ruta",
    "sala", "salsa", "salveta", "sandala", "santa", "satira", "seansa", "sekira", "sekta", "sekvenca",
    "sekvoja", "sentenca", "sfinga", "sibila", "siesta", "silueta", "simultanka", "sinusoida", "sisa", "sječa",
    "sjekira", "skala", "skripta", "smesa", "smjesa", "snaha", "sofa", "sonata", "sorta", "sova", "spirala",
    "spona", "spoznaja", "staja", "stanka", "stara", "starleta", "statueta", "stelja", "stjuardesa", "stopa",
    "strofa", "strunjača", "suita", "suma", "supernova", "supersila", "supstanca", "sušara", "svirala",
    "svraka", "svrha", "šajkača", "šala", "šansa", "šansona", "šara", "ševa", "šikara", "špranca", "špreha",
    "štafeta", "štala", "šteta", "štitnjača", "štruca", "šubara", "tangenta", "tapeta", "tarifa", "tempera",
    "teta", "tijara", "tiskara", "tombola", "topola", "torta", "tračara", "transverzala", "trasa", "trauma",
    "trešeta", "tuča", "tuja", "tunika", "turneja", "udavača", "unca", "uputa", "uspinjača", "uspostava",
    "utvara", "uvertira", "valuta", "varijanta", "večera", "velesila", "veljača", "vendeta", "vera",
    "vertikala", "vetrenjača", "videokamera", "vinjeta", "visoka", "vizita", "vjetrenjača", "vrpca", "vrtača",
    "zaliha", "zamera", "zamjera", "zaova", "zavera", "zavesa", "zavjera", "zavjesa", "zora", "žardinjera",
    "železara", "željezara", "žičara", "žirafa",
    // (ISSUES.md I-278)
    "biomasa", "bronca", "dijaspora", "elektronika", "eurozona", "evrozona", "fešta", "gluma", "juha", "karizma",
    "kaša", "ljubomora", "maca", "mašta", "mehanika", "nafta", "osveta", "panika", "pavlaka", "plazma", "potera",
    "potjera", "prosveta", "prosvjeta", "renesansa", "rosa", "soja", "stoka", "uteha", "utjeha", "vuča",
    // (1 polisa, 1 papaja: no genitive)
    "aloja", "anticiklona", "azotara", "bombona", "ciklona", "decimala", "delikatesa", "etida", "kapara", "kašeta",
    "kvarta", "mlekara", "mljekara", "nevera", "obmana", "papaja", "polisa", "preteča", "pritoka", "radiona",
    "savijača", "testera", "udova", "uljara", "viola", "šablona", "žaoka",
];
#[rustfmt::skip]
const GENITIVE_IN_A: &[&str] = &[
    "benzina", "bicikla", "bubrega", "detalja", "državljana", "franka", "građanina", "grla", "groba", "intervjua",
    "kadra", "kampa", "katolika", "kisika", "koda", "koša", "kupa", "mališana", "medija", "medvjeda", "mejla",
    "motiva", "muža", "odreda", "ogranka", "orkestra", "parka", "partizana", "perioda", "ploda", "poda", "porasta",
    "postotka", "prava", "prosvjeda", "razvitka", "registra", "rekorda", "ritma", "ruba", "ručka", "samostana",
    "semestra", "spektra", "spota", "srebra", "teatra", "tjedana", "traga", "transfera", "tunela", "učinka",
    "veterana", "vijeka", "viška", "zaostatka", "čelika", "čina", "štrajka", "žanra",
    // (the commonest behind an ordinal or 1 that a preposition does not govern: pripadnik 5. puka, na 3.
    // kolosijeku, s 1 žumanjkom)
    "aditiva", "akademika", "akorda", "antibiotika", "antitela", "antitijela", "autokluba", "bataljuna", "bedra",
    "beka", "belanjka", "bilborda", "bjelanjka", "blatobrana", "brejka", "debla", "decilitra", "dekana", "detektiva",
    "divizijuna", "doplatka", "dupina", "dušeka", "elana", "engleza", "eukariota", "eurokupa", "francuza", "galeba",
    "generalštaba", "hica", "hirurga", "hrišćanina", "igrokaza", "imendana", "imperativa", "isečka", "isječka",
    "izreza", "jedra", "juriša", "kapelana", "kapitena", "kineza", "kirurga", "kladiva", "koloseka",
    "kolosijeka", "konzula", "koplja", "kralješka", "kršćanina", "kubika", "labuda", "logotipa", "medveda",
    "megapiksela", "meridijana", "mopeda", "muharema", "napadaja", "negativa", "nisana", "objeda", "obruba", "odraza",
    "odvojka", "opoziva", "ožujka", "pištolja", "podstavka", "potomka", "preporoda", "presedana", "pretka",
    "prijestupa", "prestupa", "prireza", "privjeska", "prototipa", "psalma", "pucnja", "puka", "putokaza",
    "ramadana", "ramazana", "rascepa", "rascjepa", "redka", "redžeba", "sidra", "slapa", "srbina",
    "staleža", "stalka", "stećka", "superkupa", "tajkuna", "tenka", "teorema", "tigra", "trilijuna", "uboda",
    "ugljika", "ugriza", "ulomka", "uloška", "uragana", "vedra", "velikana", "vesla", "vijka", "viteza", "vlakna",
    "vulkana", "zdruga", "šabana", "šava", "ševala", "šoua", "žumanjka",
];

/// Feminine nouns that are the genitive of a masculine one too: litra, litar.
const AMBIGUOUS_IN_A: [&str; 8] = ["litra", "lista", "para", "snimka", "karata", "fronta", "razmera", "zraka"];

/// Whether a word in -a behind 21, 31 is feminine: 21 kuća, 21 tableta, 21 nova poruka;
/// not 21 učenika, 21 mjesta.
fn is_feminine_in_a(word: &str) -> bool {
    if feminine_a_ending(word) == Some("a")
        || [FEMININE_GENITIVE_PLURAL, FEMININE_IN_A].iter().any(|w| w.contains(&word))
    {
        return true;
    }
    if [MASCULINE_GENITIVE, NEUTER_GENITIVE, OTHER_GENITIVE, GENITIVE_IN_A].iter().any(|w| w.contains(&word)) {
        return false;
    }
    let longest = |tails: &[&str]| tails.iter().filter(|tail| word.ends_with(*tail)).map(|tail| tail.len()).max();
    longest(FEMININE_TAILS) >= longest(GENITIVE_TAILS)
}

/// Whether a word in -u behind a preposition is the accusative of a feminine noun, po 1 tabletu,
/// and not the locative of another one, u 1 satu: by its nominative or genitive in -a. The
/// masculine and neuter nouns for which that is wrong are those of the Croatian and Serbian
/// treebanks (Universal Dependencies, SET). It has their words in -u right in 94 of 100 places;
/// most of the rest are koju, svoju, njihovu, which stand behind no number. The second list and
/// the endings are the commonest nouns of hrLex and srLex 1.3 that were wrong all the same until
/// 2026-12-29: u jednu trenu, na jednu dlanu (ISSUES.md I-277).
fn is_feminine_in_u(word: &str) -> bool {
    #[rustfmt::skip]
    const MASCULINE: &[&str] = &[
        "stadiju", "laboratoriju", "sanatoriju", "mileniju", "teritoriju", "valu", "sazivu", "trendu", "rodu", "tonu",
        "paru", "trošku", "svesku", "stavku", "zglobu", "trimestru", "singlu", "neredu", "cjepivu", "uvu", "uhu",
        "međuvremenu", "skladu", "čelu", "premijeru", "svetlu", "studiju", "mozgu", "domenu", "bijegu", "raskršću",
        "opsegu", "zajmu", "vidiku", "ustupku", "stupu", "prijamu", "prepadu", "pragu", "platnu", "pijesku", "okupu",
        "okeanu", "obujmu", "kutku", "dućanu", "štandu", "ćošku", "začetku", "zakupu", "webu", "svršetku", "slivu",
        "rasporedu", "presjeku", "preseku", "prosjeku", "proseku", "panelu", "nogostupu", "manjku", "krajoliku",
        "kombiju", "izgredu", "grbu", "dovršetku", "domjenku", "dojmu", "djelokrugu", "drveću", "cilindru", "ratu",
        "tijeku", "obilju", "primjerku", "primerku", "imejlu", "jugozapadu", "redizajnu", "karnevalu", "kartelu",
    ];
    #[rustfmt::skip]
    const COMMON: &[&str] = &[
        "trenu", "kinu", "finišu", "kompu", "duelu", "gemu", "kopnu", "ušću", "topicu", "fejsbuku", "dlanu",
        "islamu", "odseku", "pesku", "hladu", "arhivu", "poluostrvu", "zalivu", "obodu", "mobu", "koledžu", "kvizu",
        "plamenu", "oprezu", "revanšu", "reliju", "tavanu", "kiosku", "srazu", "dočeku", "kostimu", "rukavu",
        "rasulu", "tanjuru", "podiju", "kolektivu", "kešu", "dimu", "urinu", "crtežu", "barelu", "pladnju", "šanku",
        "ražnju", "dublu", "čipu", "lotu", "blicu", "debiju", "volanu", "utisku", "trnju", "hostelu", "kontrastu",
        "štapu", "omotu", "neskladu", "rebru", "grmu", "obredu", "rublju", "atriju", "basenu", "sedlu", "lišću",
        "suživotu", "ferrariju", "primitku", "simpoziju", "trouglu", "imidžu", "nadimku", "naputku", "podnesku",
        "bankrotu", "topiku", "bikiniju", "kršu", "splavu", "akvariju", "rijalitiju", "odazivu", "gepeku",
        "utrošku", "lobiju", "ždrijebu", "doručku", "mozaiku", "volumenu", "ognju", "nevremenu", "umijeću",
        "arhipelagu", "luksuzu", "ultrazvuku", "suterenu", "žrebu", "bregu", "pogrebu", "limu", "kalupu", "nišanu",
        "motelu", "momku", "uratku", "kablu", "koktelu", "pokolju", "kalibru", "jarku", "vešu", "masakru", "leglu",
        "grmlju", "pikadu", "bremenu", "kovčegu", "podvigu", "srezu", "metežu", "prijestolju", "letku", "objektivu",
        "štrandu", "pozdravu", "kolokviju", "zapećku", "baražu", "dohotku", "utorku", "smiješku", "pljesku",
        "sloganu", "geslu", "izuzetku", "aplauzu", "pseudonimu", "velu", "vicu", "konzorciju", "maršu", "proplanku",
        "pepelu", "gradivu", "bojkotu", "epicentru", "potiljku", "lopovluku", "klanu", "mlinu", "spomenu",
        "zaboravu", "začeću", "rogu", "remiju", "beznađu", "makadamu", "žitiju", "algoritmu", "posjetu", "popravku",
        "deponiju", "rezu", "vosku", "šarmu", "nicku", "metku", "hendikepu", "udelu", "šlagu", "priključku",
        "padobranu", "eksplozivu", "frendu", "kapetanu", "gelu", "ukazu", "smješku", "smešku", "odzivu", "papru",
        "nagibu", "kabelu", "sladoledu", "kišobranu", "žigu", "krznu", "željezu", "valjku", "sirupu", "premazu",
        "nadbiskupu", "triku", "blagdanu", "remenu", "anđelu", "cinku", "kipu", "brandu", "plijenu", "plenu",
        "djedu", "paradajzu", "peršinu", "peršunu", "šljunku", "pedijatru", "psihijatru", "margarinu", "pekmezu",
        "prilivu", "zgoditku", "klinu", "lepku", "skalpelu", "bosiljku", "kljunu", "visku", "povezu", "zetu",
        "napitku", "užitku", "čepu", "otisku", "manevru", "robotu", "parfemu", "pilotu", "zarezu", "displeju",
        "državljaninu", "ljiljanu", "ožiljku", "sastojku", "mjehuru", "repozitoriju", "levelu", "solariju",
        "portfoliju", "butiku", "pasošu", "predsoblju", "apelu", "koncernu",
    ];
    #[rustfmt::skip]
    const TAILS: &[&str] = &[
        "gledu", "sledu", "lijedu", "padu", "jmu", "žđu", "jemenu", "ijegu", "bitku", "žetku", "nauku", "atoriju",
        "erbiju", "uljku", "osjedu", "osedu", "edelu", "redjelu", "dlošku", "eanu", "aklu", "otlu", "iluku", "zemlju",
        "rvalu", "leđu", "sljeđu", "slijeđu", "srđu", "suđu", "eatru", "astru", "xu", "obilju", "neblju", "balju",
        "krilju", "štilju", "orzu", "krugu", "lazu", "demu", "ešću", "ašću",
    ];
    let Some(stem) = word.strip_suffix('u') else { return false };
    let known = [MASCULINE, COMMON].iter().any(|words| words.contains(&word))
        || TAILS.iter().any(|tail| word.len() > tail.len() && word.ends_with(tail))
        // (u 1 radiu, s 1 studiom; but na 1 platu, na 1 statuu)
        || is_masculine_o(&format!("{stem}o")) && word != "platu" && !stem.ends_with('u');
    !known && is_feminine_in_a(&format!("{stem}a"))
}

/// Whether a word in -u with no preposition before it is the dative of a masculine or a neuter
/// noun that the lists of the genitives have: namijenjeno 1 paru, 5. djetetu.
fn is_dative_in_u(word: &str) -> bool {
    // (za 1 minutu, za 1 unuku: the accusative of a feminine one too)
    if ["minutu", "unuku", "kliku", "litru"].contains(&word) {
        return false;
    }
    let genitives = [MASCULINE_GENITIVE, NEUTER_GENITIVE, OTHER_GENITIVE, GENITIVE_IN_A];
    let genitive = word.strip_suffix('u').map(|stem| format!("{stem}a")).unwrap_or_default();
    genitives.iter().any(|words| words.contains(&genitive.as_str())) && !is_feminine_in_u(word)
}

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
    if FEMININE_UNITS.contains(&noun) {
        return Gender::Feminine;
    }
    if masculine_a_ending(noun).is_some() {
        return Gender::Masculine;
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

/// Verbs whose object is counted behind them: Popij 1-2 tablete, Igra ima 1-6
/// igrača (ISSUES.md I-125, I-140). Each by the stem of its infinitive and the
/// third person of its present, or by one where they are the same. A verb is here
/// when a feminine noun right behind it is in the accusative at least four times
/// as often as in the nominative (hr500k and SETimes.SR, CLARIN.SI 11356/1792,
/// 1843), or when it is a command of a recipe or of a program.
#[rustfmt::skip]
const WITH_OBJECT: &[&str] = &[
    "ima", "dobi/dobije", "dobiva", "dobija", "kupi", "kupova/kupuje", "proda", "prodava/prodaje", "naruči",
    "naručiva/naručuje", "plati", "plaća", "potroši", "troši", "traži", "zatraži", "potraži", "uze/uzme", "uzima",
    "popi/popije", "pi/pije", "ispi/ispije", "poje/pojede", "je/jede", "doda", "dodava/dodaje", "stavi", "stavlja",
    "koristi", "iskoristi", "pročita", "čita", "napisa/napiše", "odabra/odabere", "izabra/izabere", "bira", "zahtijeva",
    "zahteva", "čeka", "pričeka", "sačeka", "vidje/vidi", "vide/vidi", "vidi", "gleda", "pogleda", "primi", "prima",
    "donije/donese", "done/donese", "donosi", "nosi", "posla/pošalje", "sla/šalje", "ostavi", "ostavlja", "napravi",
    "pravi", "izgubi", "gubi", "osvoji", "osvaja", "pozva/pozove", "poziva", "nudi", "ponudi", "sadrža/sadrži",
    "sadržava", "otvori", "otvara", "zatvori", "pripremi", "pripravi", "nabavi", "posjeti", "poseti", "naša/nađe",
    "pronaša/pronađe", "otkri/otkrije", "ubaci", "izbaci", "baci", "dodijeli", "dodeli", "podijeli", "podeli",
    "obrisa/obriše", "izbrisa/izbriše", "ukloni", "uklanja", "unije/unese", "une/unese", "unosi", "preuze/preuzme",
    "preuzima", "snimi", "spremi", "sačuva", "čuva", "odigra", "preskoči", "propusti", "obuhvati", "obuhvaća",
    "obuhvata", "uključi", "uključiva/uključuje", "isključi", "označi", "nareza/nareže", "uli/ulije", "proguta",
    "konzumira", "instalira", "postavi", "postavlja", "preporuči", "preporuča", "preporučiva/preporučuje", "predloži",
    "zaposli", "primijeti", "primeti", "ispuni", "rezervira", "rezervisa/rezerviše", "unajmi", "iznajmi", "skuha",
    "skuva", "angažira", "angažova/angažuje", "dove/dovede", "pove/povede", "vodi", "volje/voli", "vole/voli",
    "poznava/poznaje", "upozna", "ubi/ubije", "ozlijedi", "povrijedi", "uhiti", "uhapsi", "spasi", "smjesti", "košta",
    "iznosi", "teži", "vrijedi", "vredi", "pali", "zapali", "pisa/piše", "gradi", "izgradi", "sagradi", "uvrsti",
    "ču/čuje", "svira", "odsvira", "otpjeva", "otpeva", "pruži", "pruža", "drža/drži", "zadrža/zadrži", "prihvati",
    "prihvaća", "prihvata", "predstavi", "predstavlja", "pokaza/pokaže", "prikaza/prikaže", "pokrenu/pokrene",
    "izazva/izazove", "očekiva/očekuje", "osigura", "stvori", "stvara", "usvoji", "održa/održi", "ostvari", "promijeni",
    "promeni", "omogući", "objavi", "izda", "izdava/izdaje", "vrati", "izvadi", "podignu/podigne",
    "prenese", "prebaci", "pomaknu/pomakne", "premjesti", "premesti", "okrenu/okrene", "pritisnu/pritisne",
    "dava/daje", "zabi/zabije", "postignu/postigne", "postiza/postiže", "sruši", "popravi", "zamijeni",
    "zameni", "pojača", "reza/reže", "rodi", "odgoji", "vuče", "povuče", "izvuče", "prevozi",
];

/// Verbs that say how long: Traje 1-2 godine, Kuhajte 1-2 minute.
#[rustfmt::skip]
const WITH_DURATION: &[&str] = &[
    "traja/traje", "potraja/potraje", "živje/živi", "žive/živi", "spava", "kuha", "kuva", "peka/peče", "boravi",
    "odmara", "odmori", "putova/putuje", "vježba", "vežba", "trenira", "hoda", "trča/trči", "kasni", "vozi", "miješa", "meša", "prži", "staja/stoji", "radi", "uči", "provodi", "prove/provede", "suši",
    "ohladi", "hladi", "krčka", "pirja", "dinsta", "pauzira", "miruje", "leža/leži", "sjedi", "sedi", "studira", "igra",
];

/// Their forms that do not follow the pattern.
#[rustfmt::skip]
const OBJECT_FORMS: &[&str] = &[
    "trebam", "trebaš", "trebamo", "trebate", "jesti", "pojesti", "našla", "našli", "naći", "pronašla", "pronašli",
    "pronaći", "donijeti", "peci", "pecite", "ispeci", "ispecite", "peći", "hoću", "hoćeš", "hoćemo", "hoćete", "želim",
    "želiš", "želimo", "želite", "dam", "dao", "dala", "dali", "dati", "daj", "dajte", "dajem", "prenijeti", "prenio",
    "prenijela", "vukao", "vukla", "povukao", "povukla", "izvukao", "izvukla",
];

/// The forms that are a noun or an adjective more often, by hrLex and srLex 1.3:
/// Ponude 1-2 godine stare, prodaja vozila 1-2 godine.
#[rustfmt::skip]
const NO_OBJECT_FORMS: &[&str] = &[
    "vode", "pravi", "prave", "pravim", "posla", "prodaje", "prodaju", "ponude", "ponudi", "pripreme", "pripremi",
    "uoči", "plaća", "plate", "teže", "jela", "jelo", "poziva", "pogleda", "nabave", "nabavi", "posjete", "posjeti",
    "posete", "poseti", "vozila", "vozilo", "vježba", "vežba", "igra", "podele", "podeli", "dodele", "dodeli",
    "dobiće", "igraće", "igraću", "spavaće", "spavaću", "propuste", "postave", "ostave", "odmore", "odmori", "povrede", "žive", "živi", "suše", "pile", "pila", "piti",
    "zatvore", "zatvori", "ispiti", "ispit", "kasne", "spreme", "učilo", "stoj", "staje", "staju", "je", "jeti",
];

/// What a verb before a number asks of the noun the number counts.
#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Object {
    /// Nothing: Dolazi 1-2 osobe, Uzima se 1-2 tablete, Potrebna je 1-2 godine.
    Nothing,
    /// How long: Traje 1-2 godine.
    Duration,
    /// The accusative: Popij 1-2 tablete.
    Counted,
}

/// Whether `word` is a form of one of `verbs`: the infinitive, the participle,
/// the present or the command.
pub(super) fn is_form_of(word: &str, verbs: &[&str]) -> bool {
    // (kupiti, kupio; the Serbian future kupiću)
    const INFINITIVE: [&str; 12] = ["ti", "t", "o", "la", "lo", "li", "le", "ću", "ćeš", "će", "ćemo", "ćete"];
    verbs.iter().any(|verb| {
        let (infinitive, present) = verb.split_once('/').unwrap_or((verb, verb));
        let of_infinitive = word.strip_prefix(infinitive).is_some_and(|ending| INFINITIVE.contains(&ending));
        let stem = &present[..present.len() - 1];
        let Some(ending) = word.strip_prefix(stem) else {
            return of_infinitive;
        };
        let person =
            |vowel: char| ending.strip_prefix(vowel).is_some_and(|ending| ["", "m", "š", "mo", "te"].contains(&ending));
        of_infinitive
            || match last_digit(present) {
                b'i' => person('i') || ending == "e",
                b'a' => person('a') || ["aju", "aj", "ajte", "ajmo"].contains(&ending),
                // kupuje, kupuju, kupuj; uzme, uzmu, uzmi; šalje, šalju, šalji
                _ => {
                    person('e')
                        || ["u", "i", "ite", "imo"].contains(&ending)
                        || (stem.ends_with("uj") || stem.ends_with("ij") || stem.ends_with("aj"))
                            && ["", "te", "mo"].contains(&ending)
                }
            }
    })
}

/// What the verb before the number at `start` asks for, past the words of
/// degree and the unstressed ones between them: Kupio sam 1-2 knjige, Traje
/// obično 1-2 godine.
pub(super) fn object_before(t: Text, start: usize) -> Object {
    #[rustfmt::skip]
    const BETWEEN: [&str; 29] = [
        "sam", "si", "je", "smo", "ste", "su", "ću", "ćeš", "će", "ćemo", "ćete", "bih", "bi", "bismo", "biste", "mi",
        "ti", "mu", "joj", "nam", "vam", "im", "obično", "uglavnom", "prosječno", "prosečno", "najčešće", "često",
        "uvijek",
    ];
    let mut before = t.prev_word(start);
    for _ in 0..4 {
        let word = latin(&before.word);
        let word = word.as_str();
        if !(BETWEEN.contains(&word) || APPROXIMATELY.contains(&word)) {
            break;
        }
        before = t.prev_word(before.begin);
    }
    let verb = latin(&before.word);
    let verb = verb.as_str();
    let mut earlier = t.prev_word(before.begin);
    // (• Pripremi 1-2 šalice, — Popij 1-2 tablete: a sign is no word; ISSUES.md I-305)
    let head = !earlier.word.contains(char::is_alphanumeric);
    // (a noun by its spelling is the command at the head: Pripremi 1-2 šalice)
    if NO_OBJECT_FORMS.contains(&verb) && !(head && verb.ends_with('i')) {
        return Object::Nothing;
    }
    let object = if is_form_of(verb, WITH_OBJECT) || OBJECT_FORMS.contains(&verb) {
        Object::Counted
    } else if is_form_of(verb, WITH_DURATION) {
        Object::Duration
    } else {
        return Object::Nothing;
    };
    // Dnevno se uzima 1-2 tablete: the subject
    let mut first = verb.to_owned();
    for back in 0..12 {
        let word = latin(&earlier.word);
        if word.is_empty() {
            break;
        }
        if word == "se" && back < 3 {
            return Object::Nothing;
        }
        earlier = t.prev_word(earlier.begin);
        first = word;
    }
    // There is: U sobi ima 1-2 osobe, Ima 1-2 greške; but Ima 1-2 godine
    #[rustfmt::skip]
    const PLACES: [&str; 16] = [
        "u", "na", "po", "pri", "kod", "tu", "tamo", "ovdje", "ovde", "ondje", "onde", "gdje", "gde", "danas",
        "trenutno", "svugdje",
    ];
    if ["ima", "imalo"].contains(&verb) && (head || PLACES.contains(&first.as_str())) {
        return Object::Duration;
    }
    object
}

/// Whether a noun in the genitive is a span of time: godine, sata, minuta.
fn is_span_of_time(noun: &str) -> bool {
    const STEMS: [&str; 15] = [
        "sekund", "minut", "sat", "dan", "tjed", "nedjelj", "nedelj", "sedmic", "mjesec", "mesec", "godin", "stoljeć",
        "noć", "večer", "vikend",
    ];
    ["min", "sek"].contains(&noun)
        || STEMS.iter().any(|stem| noun.strip_prefix(stem).is_some_and(|ending| ending.len() <= 4))
}

/// Whether a masculine noun in the genitive is a person or an animal, whose
/// accusative is the genitive: Igra ima jednog do šest igrača. The endings are
/// those of which, by frequency, 95 of 100 in hrLex and srLex 1.3 are; the
/// words are the commonest that end otherwise.
fn is_animate(noun: &str) -> bool {
    #[rustfmt::skip]
    const TAILS: [&str; 15] = [
        "itelja", "atelja", "ovnika", "enika", "dnika", "tnika", "ćnika", "ljenika", "davca", "davaca", "imca",
        "imaca", "ologa", "njanina", "ogaša",
    ];
    #[rustfmt::skip]
    const THINGS: &[&str] = &[
        "pokazatelja", "nazivitelja", "brojnika", "dnevnika", "tjednika", "mjesečnika", "mesečnika", "rječnika",
        "rečnika", "priručnika", "spomenika", "trenutnika", "podsjetnika", "podsetnika", "predmetnika", "zadnika",
        "prednika", "udžbenika", "cjenika", "cenika", "obavještenika",
        "poslovnika", "rudnika", "hodnika", "upitnika", "preglednika", "poslužitelja", "čimbenika", "jelovnika",
        "staklenika", "imenika", "navodnika", "plastenika", "troškovnika", "pravokutnika", "zlatnika", "cenovnika",
        "provodnika", "plamenika", "uvodnika", "molitvenika", "pothodnika", "ovratnika", "časovnika", "rokovnika",
        "štitnika", "rasadnika",
    ];
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "igrača", "suigrača", "ljudi", "čovjeka", "čoveka", "gosta", "gostiju", "člana", "članova", "korisnika",
        "radnika", "učenika", "putnika", "muškarca", "muškaraca", "studenta", "studenata", "vozača", "vojnika",
        "pacijenta", "pacijenata", "bolesnika", "klijenta", "klijenata", "kupca", "kupaca", "kandidata", "sudionika",
        "učesnika", "polaznika", "partnera", "autora", "glumca", "glumaca", "pjevača", "pevača", "plesača", "sportaša",
        "trenera", "suca", "sudaca", "svjedoka", "svedoka", "stručnjaka", "majstora", "liječnika", "lekara", "doktora",
        "asistenta", "asistenata", "inženjera", "programera", "administratora", "moderatora", "operatera", "direktora",
        "menadžera", "vlasnika", "stanara", "stanovnika", "susjeda", "suseda", "sina", "sinova", "brata", "dječaka",
        "dečaka", "mladića", "momka", "momaka", "đaka", "protivnika", "neprijatelja", "igrača", "natjecatelja",
        "takmičara", "sugovornika", "sagovornika", "govornika", "predavača", "nastavnika", "zaposlenika", "poslodavca",
        "poslodavaca", "volontera", "suradnika", "saradnika", "predstavnika", "zastupnika", "poslanika", "policajca",
        "policajaca", "vatrogasca", "vatrogasaca", "kapetana", "pilota", "mornara", "ribara", "lovca", "lovaca",
        "slušača", "pratitelja", "pratioca", "pratilaca", "gledaoca", "gledalaca", "slušaoca", "slušalaca", "čitaoca",
        "čitalaca", "psa", "pasa", "konja", "vuka", "vukova", "miša", "miševa", "mačka", "mačaka", "medvjeda", "medveda",
        "slona", "slonova", "lava", "lavova", "zeca", "zečeva", "ježa", "ježeva", "goluba", "golubova", "vola", "volova",
        "ovna", "ovnova", "jarca", "jaraca", "bika", "bikova", "pauka", "paukova", "komarca", "komaraca",
        "profesora", "novinara", "gradonačelnika", "načelnika", "župana", "premijera", "šefa", "kralja", "biskupa",
        "generala", "gospodina", "pisca", "prvaka", "pojedinca", "građanina", "državljanina", "organizatora", "tajnika",
        "nogometaša", "fudbalera", "košarkaša", "rukometaša", "tenisača", "tenisera", "vratara", "napadača", "braniča",
        "borca", "kardinala", "svećenika", "sveštenika", "župnika", "reprezentativca", "lidera", "slikara", "kipara",
        "arhitekta", "vodiča", "investitora", "sponzora", "agenta", "inspektora", "ambasadora", "veleposlanika",
        "izvođača", "proizvođača", "navijača", "dizajnera", "trgovca", "pjesnika", "pesnika", "književnika", "osnivača",
        "pastira", "seljaka", "zločinca", "rođaka", "advokata", "suparnika", "dužnika", "dužnosnika", "civila",
        "pionira", "akademika", "instruktora", "izdavača", "stranca", "invalida", "veterana", "vjernika", "vernika",
        "saveznika", "kritičara", "zubara", "prijevoznika", "prevoznika", "kirurga", "hirurga", "veterinara", "vještaka",
        "veštaka", "dragovoljca", "dobrovoljca", "ponuđača", "dobavljača", "obveznika", "obaveznika", "donatora",
        "časnika", "konobara", "potrošača", "tehničara", "blogera", "odbornika", "kontrolora", "pravnika", "kuhara",
        "kuvara", "specijalista", "specijalizanta", "naučnika", "funkcionera", "pedagoga", "rudara", "profesionalca",
        "referenta", "istraživača", "turista", "senatora", "delegata", "dioničara", "dionika", "ekonomista", "pješaka",
        "pešaka", "bankara", "redara", "lopova", "potpisnika", "carinika", "prosjaka", "siromaha", "beskućnika",
        "maloljetnika", "maloletnika", "nećaka", "ujaka", "strica", "unuka", "blizanca", "magarca", "majmuna", "jelena",
        "labuda", "galeba", "leptira", "puža", "mrava",
    ];
    masculine_a_ending(noun).is_some()
        || WORDS.contains(&noun)
        || TAILS.iter().any(|tail| noun.ends_with(tail)) && !THINGS.contains(&noun)
}

/// Whether a noun of `is_animate()` is the genitive plural alone (studenata, not
/// studenta); of the others the two are spelled the same (učenika).
fn is_animate_plural(noun: &str) -> bool {
    ["aca", "ova", "eva", "enata"].iter().any(|tail| noun.ends_with(tail)) && noun != "lopova"
        || !noun.ends_with('a')
        || ["momaka", "mačaka", "pasa"].contains(&noun)
}

/// 1 and 2 at the end of the left number of a range: it is counted with the
/// noun in the form the right number asks for, so that form does not show its
/// own case and gender as it does behind a single number (ISSUES.md I-125,
/// I-140): jedan do dva dana, jedno do dva mjesta, jedna do dvije godine, jedan
/// do pet gostiju, dvije do pet godina. What a preposition asks for stays (od
/// jednog do dva sata, nakon jedne do pet godina), but the accusative is that of
/// the left number (za jednu do dvije godine), and so is what a verb asks for
/// (Traje jednu do dvije godine, Igra ima jednog do šest igrača). `governing` is
/// the preposition, `object` what the verb asks for.
fn one_of_range(words: &mut String, right: &str, governing: &str, object: Object, noun: &str) {
    // (Tableta 1-2 dnevno)
    let how_often = ["dnevno", "tjedno", "nedeljno", "sedmično", "mjesečno", "mesečno", "godišnje"];
    if noun.len() < 3 || NOT_COUNTED.contains(&noun) {
        return;
    }
    let token = last_token(words);
    if how_often.contains(&noun) {
        if &words[token..] == "jedno" {
            say(words, token, "jedan");
        }
        return;
    }
    let digits = right.as_bytes();
    let teen = digits.len() > 1 && digits[digits.len() - 2] == b'1';
    let few = !teen && matches!(last_digit(right), b'2'..=b'4');
    let gender = range_gender(noun, few);
    let with = ["s", "sa"].contains(&governing);
    let genitive = WITH_GENITIVE.contains(&governing) && !with;
    let accusative = ["za", "kroz", "na", "u", "uz"].contains(&governing)
        || object == Object::Counted
        || object == Object::Duration && is_span_of_time(noun);
    let agreed = match &words[token..] {
        "dva" if !few && gender == Gender::Feminine => return say(words, token, TWO_FEMININE),
        "jedna" | "jedne" => true,
        // 1-2 kampanje, 1-2 postaje: neuter by their ending
        "jedno" => gender == Gender::Feminine,
        // torbi, kazni: masculine by their ending, as sati and mjeseci are
        "jedan" => !few && FEMININE_GENITIVE_PLURAL.contains(&noun) || accusative && is_animate(noun),
        // (za jedan do dva dana; Dolazi jedan do tri kolege)
        "jednog" | "jednu" => !few || accusative || with || masculine_a_ending(noun) == Some("e"),
        // u sekundi, na gostiju: the endings of the locative, but the genitive plural
        "jednoj" | "jednom" => !few && !(WITH_LOCATIVE.contains(&governing) && !accusative),
        _ => false,
    };
    if !agreed || few && genitive {
        return;
    }
    let form = if WITH_INSTRUMENTAL.contains(&governing) && !accusative {
        // (s jednom do dvije osobe)
        if few && !with {
            return;
        }
        if gender == Gender::Feminine { "jednom" } else { "jednim" }
    } else if genitive {
        if gender == Gender::Feminine { "jedne" } else { "jednog" }
    } else {
        match gender {
            Gender::Masculine if accusative && is_animate(noun) => "jednog",
            Gender::Masculine => "jedan",
            Gender::Neuter => "jedno",
            Gender::Feminine if accusative => "jednu",
            Gender::Feminine => "jedna",
        }
    };
    say(words, token, form);
}

/// The preposition that governs the number after `prev`: that word itself, the one
/// before a word of degree (prije otprilike 1 minute), or the one of the counted phrase
/// a conjunction joins this one to (s 1 retkom i 1 stupcem; ISSUES.md I-175), and whether
/// it is that phrase's.
fn governing(t: Text, prev_raw: &Prev, prev: &str) -> (String, bool) {
    // (od preostalih 21 poglavlja, od svojih 21 godina)
    let of_these = ["preostalih", "preostalog", "ovih", "tih", "onih", "svojih", "njegovih", "njihovih", "naših"];
    if APPROXIMATELY.contains(&prev) || of_these.contains(&prev) {
        return (latin(&t.prev_word(prev_raw.begin).word), false);
    }
    if ["i", "ili", "te"].contains(&prev)
        && let Some(preposition) = governing_before(t, prev_raw.begin)
    {
        return (preposition, true);
    }
    (prev.to_owned(), false)
}

/// The preposition before the counted phrases that end at `end`: s 1 retkom, 2 stupca i.
fn governing_before(t: Text, mut end: usize) -> Option<String> {
    for _ in 0..4 {
        let number = t.counted_before(end)?;
        let mut before = t.prev_word(number);
        let mut word = latin(&before.word);
        if APPROXIMATELY.contains(&word.as_str()) {
            before = t.prev_word(before.begin);
            word = latin(&before.word);
        }
        let word = word.as_str();
        if ["i", "ili", "te"].contains(&word) {
            end = before.begin;
        } else if word.is_empty() && t.has_before(before.end, ",") {
            end = before.end - 1;
        } else {
            let prepositions = [WITH_GENITIVE, WITH_LOCATIVE, WITH_DATIVE, WITH_INSTRUMENTAL, &["kroz", "uz"]];
            return prepositions.iter().any(|words| words.contains(&word)).then(|| word.to_owned());
        }
    }
    None
}

/// The word that governs the number at `start` (`governing()`).
fn governor_at(t: Text, start: usize) -> String {
    let prev_raw = t.prev_word(start);
    let prev = latin(&prev_raw.word);
    governing(t, &prev_raw, &prev).0
}

/// The end of what makes the number that ends at `end` a count of times: 2x,
/// 2×, 2-puta.
fn times_at(t: Text, end: usize) -> Option<usize> {
    compound_word(t, end).filter(|(word, _)| word.starts_with("put")).map(|(_, stop)| stop).or_else(|| t.times_end(end))
}

/// The word written on by a hyphen to the number that ends at `end`, and its
/// end: 2-godišnji, 5-dnevni. Without the hyphen only the second parts of such words that are
/// no word of their own: 2godišnji, 3sobni (ISSUES.md I-251), but 5članova, 2tjedna.
fn compound_word(t: Text, end: usize) -> Option<(String, usize)> {
    #[rustfmt::skip]
    const GLUED: [&str; 12] = [
        "godišnj", "dnevn", "mjesečn", "mesečn", "satn", "minutn", "sedmičn", "struk", "katn", "sobn", "postotn",
        "tinjak",
    ];
    let hyphen = t.at(end) == b'-';
    let begin = end + usize::from(hyphen);
    if !t.lowercase_at(begin) {
        return None;
    }
    let mut stop = begin;
    while stop < t.len() && t.is_word(stop) && !t.is_digit(stop) {
        stop += 1;
    }
    let word = latin(t.str(begin, stop));
    // (7dnevno.hr is a name of the net)
    if !hyphen && t.at(stop) == b'.' && t.is_letter(stop + 1) {
        return None;
    }
    if !hyphen && !GLUED.iter().any(|part| word.strip_prefix('o').unwrap_or(&word).starts_with(part)) {
        return None;
    }
    (word.starts_with("put") || word.len() >= 4 && !t.is_digit(stop)).then_some((word, stop))
}

/// A number with an ending of its own word written on to it by a hyphen, and the end of
/// that: 90-ih devedesetih, 5-og petog, 7-mi sedmi, 10-ak desetak, 5-ero petero, 2-oje
/// dvoje (ISSUES.md I-187). A vowel alone only behind a decade, 90-e: 5-a is a class. The same
/// written on without the hyphen, 90ih, 20ak, 5tog, but for a letter alone (I-251).
fn with_ending(r: &NumberReader, t: Text, digits: &str, end: usize) -> Option<(String, usize)> {
    #[rustfmt::skip]
    const ENDINGS: &[&str] = &[
        "ih", "im", "ima", "og", "oga", "eg", "ega", "oj", "om", "em", "ome", "omu", "a", "e", "i", "o", "u",
    ];
    let hyphen = t.at(end) == b'-';
    let begin = end + usize::from(hyphen);
    if !t.lowercase_at(begin) {
        return None;
    }
    let mut stop = begin;
    while stop < t.len() && t.is_word(stop) && !t.is_digit(stop) {
        stop += 1;
    }
    // (60-e-70-e godine, but not 5-a-1)
    if t.is_digit(stop) || t.at(stop) == b'-' && t.is_digit(stop + 1) {
        return None;
    }
    let word = latin(t.str(begin, stop));
    let word = word.as_str();
    // (90e godine; 2em of a style sheet)
    let bare = word.len() == 1 && !latin(t.next_word(stop).word).starts_with("godin");
    if !hyphen && (bare || word == "em") {
        return None;
    }
    let value = small_value(digits);
    let cardinal = r.number_to_words(digits);
    let token = last_token(&cardinal);
    let stem = ordinal_stem(&cardinal[token..]);
    if ["ak", "tak", "njak"].contains(&word) {
        return match value {
            100 => Some(("stotinjak".to_owned(), stop)),
            10..=19 => Some((cardinal + "ak", stop)),
            20..=90 if value % 10 == 0 => Some((cardinal + "ak", stop)),
            _ => None,
        };
    }
    // petero, petoro, peteročlana, petorica; dvoje, dvojica
    let people = word.strip_prefix('t').unwrap_or(word);
    let collective = match value {
        2 | 3 if people.starts_with("oj") => Some(if value == 2 { "dv" } else { "tr" }),
        4 if ["er", "or"].iter().any(|head| people.starts_with(head)) => Some("četv"),
        5..=20 if ["ero", "oro", "eri", "ori"].iter().any(|head| people.starts_with(head)) => Some(stem.as_str()),
        _ => None,
    };
    if let Some(stem) = collective {
        return Some((format!("{}{stem}{people}", &cardinal[..token]), stop));
    }
    // (5-ti, 7-mi, 1-vi, 3-ći: the last letter of the stem is written too)
    let last = stem.chars().next_back()?;
    let doubled = word.strip_prefix(last).filter(|ending| ENDINGS.contains(ending));
    let decade = value >= 20 && value % 10 == 0;
    let ending = doubled.or_else(|| {
        let written = ENDINGS.contains(&word) && (word.len() > 1 || decade && word == "e");
        written.then_some(word)
    })?;
    Some((ordinal(r, digits, ending), stop))
}

/// The adjective that a percent sign and its ending make behind a number that ends at `end`,
/// and its end: 70%-tni, 5 %-na postotni, postotna (ISSUES.md I-252).
fn percent_adjective(t: Text, end: usize) -> Option<(String, usize)> {
    #[rustfmt::skip]
    const ENDINGS: [&str; 13] = [
        "i", "a", "o", "e", "u", "og", "oga", "om", "ome", "im", "ih", "oj", "ima",
    ];
    let sign = end + usize::from(t.at(end) == b' ');
    if !t.has(sign, "%-") || !t.lowercase_at(sign + 2) {
        return None;
    }
    let word = t.next_word(sign + 2);
    let written = latin(word.word);
    let ending = written.strip_prefix('t').unwrap_or(&written).strip_prefix('n')?;
    ENDINGS.contains(&ending).then(|| (format!("{PERCENT_ADJECTIVE}{ending}"), word.end))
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
    if date.month == date.day_end + 1 && is_labelled(t, pos, date.month_end + 1) {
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
    if !next.lowercase && !t.is_time_or_score(next.begin) {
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

/// The words before a clock time written with a period, and those after it.
#[rustfmt::skip]
const BEFORE_TIME: &[&str] = &[
    "u", "od", "do", "oko", "između", "izmedju", "iza", "prije", "pre", "poslije", "posle", "nakon",
    "točno", "tačno", "sati", "sat", "sata",
];
#[rustfmt::skip]
const AFTER_TIME: &[&str] = &[
    "h", "sati", "sat", "sata", "čas", "časa", "časova", "ujutro", "navečer", "uvečer", "uveče", "popodne", "poslijepodne",
    "poslepodne", "prijepodne", "prepodne",
];

/// Units that are written out, by their stems
#[rustfmt::skip]
const UNITS_IN_WORDS: &[&str] = &[
    "post", "odst", "postotak", "postotk", "procent", "procenat", "promil", "metar", "metr", "kilometar",
    "kilometr", "centimetar", "centimetr", "milimetar", "milimetr", "litar", "litr", "mililitar", "mililitr",
    "gram", "kilogram", "miligram", "mikrogram", "ton", "hektar", "stupnjev", "stupnj", "stepen", "eur", "evr",
    "kun", "dinar", "mark", "marak", "dolar", "franak", "frank", "franak", "funt", "tisuć", "hiljad", "milijun",
    "milion", "milijard", "bod", "bodov", "poen", "put", "bar", "volt", "inč", "sekund", "minut", "mmol", "µg",
    "μg", "mcg", "ha", "m2", "m3", "m²", "m³", "km2", "km²", "rsd",
];

/// The words before a telephone number and other numbers that are no amount.
#[rustfmt::skip]
const TELEPHONE: &[&str] = &[
    "telefon", "telefona", "telefonu", "tel", "mob", "mobitel", "mobitela", "faks", "fax", "broj",
    "broju", "brojem", "žiro", "iban", "račun", "računa", "računu", "poštanski", "nazovite",
    "nazovi", "zovite", "zovi", "pozovite", "pozovi", "gsm",
];

/// Two dates that a dash joins at `i` after the word `prev`, both in the genitive, and
/// the end of what they take: petog desetog do petnaestog desetog. Without the
/// period behind the first month (5.10-15.10.) only behind a word of time or with an
/// en dash, and with a month of one digit (od 1.9-30.9. u Zagrebu) only behind od where
/// the sentence goes on: a decimal's last period ends it.
fn dates(r: &NumberReader, t: Text, i: usize, prev: &str) -> Option<(String, usize)> {
    let range = t.date_range(i)?;
    let (left, begin) = (&range.left, range.begin);
    let of_year = t.parse_date(begin);
    let dash = begin >= 3 && dash_at(t, begin - 3);
    let told = match left.len() {
        3 => true,
        _ if range.dotted => true,
        _ if left[1].len() == 1 => {
            prev == "od" && (of_year.is_some() || t.next_word(t.digits_end(t.digits_end(begin) + 1) + 1).lowercase)
        }
        _ => dash || BEFORE_TIME.contains(&prev),
    };
    // (95% CI 1.02–1.08.)
    let interval =
        ["ci", "or", "rr", "hr", "sd", "interval", "raspon", "rasponu"].contains(&prev.to_lowercase().as_str());
    if !told || left.len() == 2 && (interval || is_labelled(t, i, begin) || t.is_version(i)) {
        return None;
    }
    let (right, end) = match of_year {
        Some((end, groups)) => {
            let mut date = date_to_words(r, &groups, "og");
            let end = t.date_period_end(end, &mut date);
            (date, end)
        }
        None => short_date(r, t, begin, false)?,
    };
    let first = match left[..] {
        [day, month, year] => date_to_words(r, &[day, month, year], "og"),
        _ => join_parts([ordinal(r, left[0], "og"), ordinal(r, left[1], "og")]),
    };
    Some((first + " do " + &right, end))
}

/// The words before opening hours, and the days
#[rustfmt::skip]
const TIME_WORDS: &[&str] = &[
    "vrijeme", "vreme", "radi", "radimo", "rade", "otvoreno", "otvoren", "otvorena", "termin", "satnica",
    "ponedjeljak", "ponedeljak", "ponedjeljkom", "ponedeljkom", "utorak", "utorkom", "srijeda", "sreda",
    "srijedom", "sredom", "četvrtak", "četvrtkom", "petak", "petkom", "subota", "subotom", "nedjelja", "nedelja",
    "nedjeljom", "nedeljom", "vikendom", "praznikom", "blagdanom", "danom", "danima", "dan", "dana", "terminu",
    "pon", "uto", "sri", "sre", "čet", "pet", "sub", "ned", "ponedjeljka", "ponedeljka", "petka", "subote",
    "nedjelje", "nedelje", "rada", "ureda", "šaltera", "trgovine", "ljekarne", "apoteke", "ambulante",
    "knjižnice", "biblioteke", "banke", "pošte", "smjena", "smena", "smjeni", "smeni", "smjenu", "smenu", "dežurstvo",
    "dežurstva", "dežurna", "dežuran", "dežurni",
];

/// Whether a word, in small letters, stands before a clock time or opening hours.
fn is_time_word(word: &str) -> bool {
    BEFORE_TIME.contains(&word) || TIME_WORDS.contains(&word)
}

/// ½ šalice, 1½ kg, ¾ sata, x², 5 ‰.
static SIGNS: SignWords = SignWords {
    fractions: [('½', "pola"), ('¼', "četvrt"), ('¾', "tri četvrt"), ('⅓', "trećina"), ('⅔', "dvije trećine")],
    and: "i",
    half: "pol",
    squared: "na kvadrat",
    cubed: "na treću",
    per_mille: ["promil", "promila", "promila", "promila", "promila"],
};

/// How a range is known whose dash has blanks around it.
static RANGES: RangeWords = RangeWords {
    between: &[("od", ""), ("između", "i"), ("izmedju", "i")],
    declines_units: false,
    is_time: is_time_word,
    after_time: AFTER_TIME,
    is_month: is_month_genitive,
    names_month: is_month,
    short_months: SHORT_MONTHS,
};

/// Two clock times with a period, the first at `i` after the word `prev`, in
/// words, and their end: 8.30–16.00, od 8.30-16.00, od 7.30-20 sati, 8.30–16:00. A
/// unit behind them makes them decimals (od 1.50–2.50 m), and they are times only
/// where a word says so, or with an en dash between round minutes (ISSUES.md
/// I-156; not CI 1.07–1.19).
fn period_range(r: &NumberReader, t: Text, i: usize, prev: &str) -> Option<(String, usize)> {
    // The hours, the minutes, the end, and whether a colon stands between them
    let time_at = |pos: usize| {
        let hours_end = t.digits_end(pos);
        let end = t.digits_end(hours_end + 1);
        let (hours, minutes) = (t.str(pos, hours_end), t.str(hours_end + 1, end));
        ((1..=2).contains(&hours.len())
            && matches!(t.at(hours_end), b'.' | b':')
            && minutes.len() == 2
            && small_value(minutes) < 60
            && small_value(hours) < 24 + i64::from(small_value(minutes) == 0))
        .then_some((hours, minutes, end, t.at(hours_end) == b':'))
    };
    let (hours, minutes, left_end, left_colon) = time_at(i)?;
    let begin = t.behind_dash(left_end)?;
    // (Radno vrijeme: 8.00-12.00 i 13.00-15.00)
    let before = t.behind_time_word(i, |word| is_time_word(&word.to_lowercase()));
    let before = before || t.behind_date(i); // 5.10. 18.00-19.00 sati
    let round = |minutes: &str| minutes.ends_with(['0', '5']);
    let bare_end = t.digits_end(begin);
    let bare = t.str(begin, bare_end);
    let (right, right_hours, end, both_round, colon) =
        if let Some((right_hours, right_minutes, end, colon)) = time_at(begin) {
            let both_round = round(minutes) && round(right_minutes);
            (r.time_to_words(&[right_hours, right_minutes]), right_hours, end, both_round, colon)
        } else if (1..=2).contains(&bare.len())
            && !bare.starts_with('0')
            && small_value(bare) <= 24
            && round(minutes)
            && ["", "h", "č"].contains(&latin(t.letters_at(bare_end)).as_str())
            && !(matches!(t.at(bare_end), b'.' | b',' | b':' | b'-' | b'/') && t.is_digit(bare_end + 1))
        {
            (r.number_to_words(bare), bare, bare_end, true, false)
        } else {
            return None;
        };
    // Two with a colon are Text::clock_range()'s, which has refused them
    if left_colon && colon {
        return None;
    }
    let next = t.next_word(end);
    let word = latin(next.word).to_ascii_lowercase();
    let after = next.lowercase && AFTER_TIME.contains(&word.as_str());
    // (od 8.00–20.00 s prekidom, s Ivanom: the preposition)
    let preposition = word == "s" && !t.next_word(next.end).word.is_empty();
    let is_unit = [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| units.contains(&word.as_str())) && !preposition
        || is_one_of_stems(&word, UNITS_IN_WORDS)
        || ["četvorn", "kvadratn", "kubn", "kubičn"].iter().any(|stem| word.starts_with(stem))
        || unit_at(t, end).is_some();
    // (8.30–12.00/13.00–16.30)
    let goes_on = matches!(t.at(end), b'.' | b',' | b':' | b'-') || t.at(end) == b'/' && time_at(end + 1).is_none();
    if !after && is_unit || goes_on && t.is_digit(end + 1) {
        return None;
    }
    // (od 8.30-16.00, radi od 0.00-24.00, but not oko 0.02-0.03)
    let hour = hours != "0" || minutes == "00" && small_value(right_hours) > 0 || small_value(right_hours) > 3;
    let bare_colon = left_colon && end == bare_end;
    // (Ivan 3:16-18: only od 7:30-20 or 7:30-20 sati)
    // (od 17.36–19.24: with the en dash behind a preposition of time)
    let exact = before
        && dash_at(t, left_end)
        && ["od", "u", "između", "izmedju"].contains(&prev)
        && small_value(hours) > 4
        && small_value(right_hours) >= small_value(hours);
    let told = after || before && (both_round || exact) && hour && (!bare_colon || prev == "od");
    let told = told || dash_at(t, left_end) && both_round && !bare_colon || (left_colon || colon) && !bare_colon;
    told.then(|| (r.time_to_words(&[hours, minutes]) + " do " + &right, end))
}

/// A number with its unit's sign: deset posto, jedan zarez pet stupnja Celzija.
fn with_unit(r: &NumberReader, number: &Decimal, (unit, _, scale): UnitAt, prev: &str) -> String {
    let words = match number.fraction {
        None => return count(r, number.whole, unit, scale, prev),
        Some(fraction) if number.comma => decimal(r, number.whole, fraction),
        Some(fraction) => r.number_to_words(number.whole) + r.separator_words(b'.') + &r.digit_group_to_words(fraction),
    };
    format!("{words} {}{scale}", unit.genitive_singular)
}

/// Whether what stands behind a number that ends at `pos` measures it: a unit's sign or
/// abbreviation, or its name (5 °C, 200 ml, 120 km/h, 20 godina).
fn is_measured(t: Text, pos: usize) -> bool {
    #[rustfmt::skip]
    const OTHER_UNITS: &[&str] = &[
        "lm", "nm", "V", "kV", "mA", "Ah", "mAh", "VA", "kVA", "kom", "kn", "KM", "kcal", "kJ", "ha", "Nm", "ppm", "K",
        "mmol", "Mbps", "dB", "rpm", "KS",
    ];
    let next = t.next_word(pos);
    let word = latin(next.word);
    let small = word.to_ascii_lowercase();
    // (od 2 do 3 s Ivanom: the preposition)
    unit_at(t, pos).is_some()
        || OTHER_UNITS.contains(&word.as_str())
        || [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| units.contains(&small.as_str()))
            && !is_preposition_s(t, &next)
        || next.lowercase
            && (is_one_of_stems(&word, UNITS_IN_WORDS)
                || is_one_of_stems(&word, &["godin", "dan", "mjesec", "mesec", "tjed", "sat"])
                || AFTER_TIME.contains(&word.as_str()))
}

/// Whether two numbers of three digits and more that a hyphen joins are a range, for the
/// second of which, ending at `pos`, a unit or a counted noun follows: 200-250 ml,
/// 150-200 ljudi. Behind a `name` only a unit tells it (Boeing 737-800 zrakoplova).
fn is_counted_range(t: Text, pos: usize, name: bool) -> bool {
    let next = t.next_word(pos);
    let word = latin(next.word);
    let word = word.as_str();
    let counted = || {
        next.begin > pos
            && next.lowercase
            && word.len() > 3
            && !NOT_COUNTED.contains(&word)
            && !is_predicate("", word)
            && !WITH_GENITIVE.contains(&word)
            && (word.ends_with('a') || ["ljudi", "gostiju", "riječi", "reči", "stranice"].contains(&word))
    };
    is_measured(t, pos) || !name && counted()
}

/// Whether another year is joined to the one that ends at `end`: u svibnju 2023. i 2024.,
/// listopad 2023./2024. The rules of the ranges and the lists read both.
fn is_before_another_year(t: Text, end: usize) -> bool {
    let after = end + usize::from(t.at(end) == b'.');
    let word = t.next_word(after);
    let joined = word.begin > after && ["i", "ili", "te", "do", "odnosno"].contains(&latin(word.word).as_str());
    let link = t.behind_dash(t.skip_spaces(after)).unwrap_or(after + usize::from(t.at(after) == b'/'));
    let link = if joined { word.end } else { link };
    let year = t.skip_spaces(link);
    link > after && is_year(t.str(year, t.digits_end(year)))
}

/// Whether an en dash or an em dash stands at `pos`.
fn dash_at(t: Text, pos: usize) -> bool {
    t.has(pos, "\u{2013}") || t.has(pos, "\u{2014}")
}

/// The Croatian constructs at position `i` (a digit)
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
    let governor = governing(t, &prev_raw, prev).0;
    let governor = governor.as_str();

    if !in_range {
        read_glued_minus(t, i, out);
    }
    if t.is_ip_address(i) {
        return None; // group by group
    }
    // A range of two times with a colon: 8:30–16:00, 08:00-16:00
    if !in_range && let Some(([left, right], stop)) = t.clock_range(i) {
        out.push_str(&(r.time_to_words(&left) + &Link::Dash.join() + &r.time_to_words(&right)));
        return Some(stop);
    }
    // Two dates: 5.10.-15.10., od 1.9-30.9., od 25.12-31.12.2026.
    if !in_range && let Some((words, stop)) = dates(r, t, i, prev) {
        out.push_str(&words);
        return Some(stop);
    }
    // Two hours with their unit: od 8h-16h
    if !in_range
        && !leading_zero
        && let Some((stop, begin)) = t.hours_range(i)
    {
        let hours =
            if stop > end { r.time_to_words(&[digits, t.str(end + 1, stop)]) } else { r.number_to_words(digits) };
        out.push_str(&(hours + " h do "));
        return Some(begin);
    }
    // A range of two times with a period: 8.30–16.00, 7:30-20 sati
    if !in_range && let Some((words, stop)) = period_range(r, t, i, prev) {
        out.push_str(&words);
        return Some(stop);
    }

    // A leading zero is read digit by digit by the shared path (007, 0,5,
    // 01), except in a date or a time written with one: 07.10.2026., 05.03.,
    // u 08.30
    if leading_zero && !(end - i == 2 && t.at(end) == b'.') {
        return None;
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
    // "godine" followed; a listener's report of 2026-11-18). So it is behind the
    // month in every case: 29. decembar 2026., u srpnju 2024. (ISSUES.md I-276)
    // Without the period the number may count what follows: u svibnju 1500 ljudi
    let of_month = || {
        let next = t.next_word(end + usize::from(t.at(end) == b'.'));
        let noun = latin(next.word);
        // (18. maj 1964. godina, u veljači 1970. godini: in the case of the noun)
        let of_noun = ["godina", "godini", "godinu"].contains(&noun.as_str());
        // (Plata u junu 1200 KM, u kolovozu 1100 %)
        let amount = noun != "godine" && is_measured(t, end) || ["RSD", "HRK"].contains(&next.word);
        // (u ožujku 2007 godine, u lipnju 2012 održan je)
        let year = noun == "godine" || value > 1900 && value != 2000;
        let alone = t.at(end) == b'.' || year || !next.lowercase || NOT_COUNTED.contains(&noun.as_str());
        let shortened = SHORT_MONTHS.contains(&prev) && t.is_behind_day(&prev_raw);
        alone && !of_noun && !amount && is_year(digits) && (is_month(prev) || shortened)
    };
    // (5. travnja 1523 - 1596: with no periods no rule reads the second year)
    let of_two = || is_before_another_year(t, end) && (t.at(end) == b'.' || !is_month_genitive(prev));
    if !in_range
        && !leading_zero
        && end - i == 4
        && (is_month_genitive(prev) || of_month())
        && !of_two()
        && !t.is_separator_between_digits(end)
        && !matches!(t.at(end), b'-' | b'/')
        && !t.is_colon_in_number(end)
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
    if end - i <= 2 && (0..=24).contains(&value) && t.at(end) == b'.' && two_minutes_after(end) {
        let minutes = t.str(end + 1, end + 3);
        let mm = small_value(minutes);
        let after = end + 3;
        let glued_more = matches!(t.at(after), b'.' | b',') && t.is_digit(after + 1);
        let colon_after = t.is_colon_in_number(after);
        let next_raw = t.next_word(after);
        let date_like = t.at(after) == b'.' && prev != "u" && (1..=12).contains(&mm) && (1..=31).contains(&value);
        let ahead = prev_raw.ahead;
        let after_sada = prev == "je"
            && ahead >= 3
            && (t.bytes(ahead - 3, ahead).eq_ignore_ascii_case(b"sad")
                || (ahead >= 4 && t.bytes(ahead - 4, ahead).eq_ignore_ascii_case(b"sada")));
        let context = in_range
            || BEFORE_TIME.contains(&prev)
            || t.behind_date(i)
                && unit_at(t, after).is_none()
                && !is_one_of_stems(&latin(next_raw.word), UNITS_IN_WORDS)
            || after_sada
            // (između 8.00 i 16.00, u 9.30 i 11.15; not između 1.20 i 1.40 eura)
            || ["i", "ili"].contains(&prev)
                && t.before_joined_time(&prev_raw)
                    .is_some_and(|before| BEFORE_TIME.contains(&latin(&before.word).as_str()))
                && unit_at(t, after).is_none()
                && !is_one_of_stems(&latin(next_raw.word), UNITS_IN_WORDS)
            || (next_raw.lowercase
                && AFTER_TIME.contains(&latin(next_raw.word).as_str())
                && next_raw.begin <= after + 1);
        // (oko 0.02-0.03 mg)
        let context = context && (in_range || t.decimal_range(i).is_none());
        if mm <= 59 && (value < 24 || mm == 0) && !glued_more && !colon_after && !date_like && context {
            out.push_str(&r.time_to_words(&[digits, minutes]));
            return Some(after);
        }
    }

    // 5. a i 5. b razreda; 1., 2. i 3. razred, 2023./2024.; 5 °C–10 °C; 0,5-1 ml
    if !in_range {
        // (točkama 5.a i 5.b odjeljka 3.: points of a law)
        if let Some(classes) = t.class_chain(i, JOINING).filter(|_| label(prev).is_none()) {
            let ending = ordinal_ending(t, i, classes.end, &[digits], &latin(classes.noun));
            if !ending.is_empty() {
                out.push_str(&classes.words(|number| ordinal(r, number, ending)));
                return Some(classes.end);
            }
        }
        if let Some(chain) = t.ordinal_chain(i, JOINING)
            && let Some((words, stop)) = chain_words(r, t, i, &chain)
        {
            out.push_str(&words);
            return Some(stop);
        }
        // (u omjeru 30%-70%: two shares)
        let before_shares = if ["je", "bio", "iznosi"].contains(&prev) {
            latin(&t.prev_word(prev_raw.begin).word)
        } else {
            prev.to_owned()
        };
        /// What is made of two shares: Posjed lopte: 45%-55%
        #[rustfmt::skip]
        const SHARES: &[&str] = &[
            "omjer", "omer", "odnos", "razmjer", "razmer", "podjel", "podel", "raspodjel", "raspodel", "posjed",
            "posed", "rezultat", "referendum", "izbor", "smjes", "smes", "sastav", "dijel", "podijel", "deli",
            "podeli",
        ];
        let shares =
            is_one_of_stems(&before_shares, &["omjer", "omer", "odnos", "razmjer", "razmer", "podjel", "podel"])
                || ["dijel", "podijel", "deli", "podeli"].iter().any(|stem| before_shares.starts_with(stem));
        if let Some(UnitRange { left, right, minus }) =
            t.unit_range(i, &UNITS, CELSIUS).filter(|range| !shares && !t.are_shares(i, range, SHARES))
        {
            let join = Link::Dash.join();
            let words = with_unit(r, &left.0, left.1, governor) + &join + minus;
            out.push_str(&(words + &with_unit(r, &right.0, right.1, governor)));
            return Some(right.1.1);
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
            let noun_after = |end: usize| {
                Some(counted_behind(t, end))
                    .filter(|noun| noun.lowercase || is_mark(t, noun))
                    .map(|noun| noun_of(t, &noun))
            };
            // 500–1.000 kuna, 500-1.000 kuna: petsto do tisuću; the loop reads
            // the right number, as every one with its thousands set off
            if !dotted
                && t.thousands_range(digits, end) == Some(c)
                && let Some(right_end) = t.thousands_end(c, link.is_dash())
            {
                let mut words = r.number_to_words(digits);
                agree(t, i, right_end, &mut words);
                let noun = noun_after(right_end).unwrap_or_default();
                one_of_range(&mut words, t.str(c, right_end), governor, object_before(t, i), &noun);
                out.push_str(&(words + &join));
                return Some(c);
            }
            // 716-844 is a telephone number, but 200-250 ml a range (ISSUES.md I-189)
            let short = end - i <= 2 || end - i == 4 && right_end - c == 4;
            let measured = || {
                let name = prev_capital && !starts_clause(t.at(prev_raw.ahead.wrapping_sub(1)));
                end - i == 3
                    && !(i > 0 && b"-/+.,)".contains(&t.at(i - 1)))
                    && !TELEPHONE.contains(&prev)
                    && is_counted_range(t, right_end, name)
            };
            // Core i7-8700, Zapisnik 12-2023, formacija 4-2-3-1, doziranje 1-0-1: no range
            // (ISSUES.md I-280); but [a-z0-9], EF-S10-22mm
            let written_on = || t.after_letter(i) && (digits, right) != ("0", "9");
            let year = || end - i <= 2 && right_end - c == 4 && is_year(right);
            let of_name = || t.is_in_chain(i, right_end) || (written_on() || year()) && !is_measured(t, right_end);
            if matches!(link, Link::Hyphen)
                && !dotted
                && (small_value(right) <= value || right_end - c > 4 || !(short || measured()) || of_name())
            {
                return None;
            }
            // Hajduk je pobijedio 3–1: a result (ISSUES.md I-188); but od 10–5, 22–6 h,
            // 1998–99
            if link.is_dash()
                && !dotted
                && end - i <= 2
                && right_end - c <= 2
                && small_value(right) <= value
                && !(t.at(right_end) == b'.' && t.next_word(right_end + 1).lowercase)
                && !["od", "do", "između", "izmedju", "oko"].contains(&prev)
                && !is_measured(t, right_end)
            {
                return None;
            }
            // Ordinals: both numbers have their period, or the second alone,
            // which is then the first one's too (5-7. listopada, 1–4. razred,
            // 5–7. 10. 2026.; ISSUES.md I-138). A year and the ordinal of another phrase are
            // no two of one noun: prvog kvartala 2011. i 1. kvartala 2012. (I-278)
            let apart = matches!(link, Link::Word(_)) && is_year(digits) && right_end - c <= 2;
            if (dotted || small_value(right) > value) && !apart {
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
                    let counted = |number: &str| is_counted_year(prev, number, &noun);
                    let years = is_year(digits) && is_year(right) && !(counted(digits) && counted(right));
                    let several = matches!(&link, Link::Word(word) if word != "do");
                    let after = right_end + 1;
                    if (noun_raw.lowercase || t.class_letter(after).is_some()) && right_end - c <= 4 {
                        let ending = if is_month_genitive(&noun) {
                            "og"
                        } else if let Some(ending) =
                            label_ending(t, i, right_end + 1, true).filter(|_| !years || is_article(right))
                        {
                            ending
                        } else if years {
                            if matches!(link, Link::Word(_)) { year_ending(t, i, right_end, several) } else { "e" }
                        } else {
                            ordinal_ending(t, i, after, &[digits, right], &noun)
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
                    if dotted && end - i == 4 && right_end - c == 4 && !(is_article(right) && law_follows(t, i, after))
                    {
                        // u 2002. i 2003.; behind a dash as from one to the other
                        let ending =
                            if matches!(link, Link::Word(_)) { year_ending(t, i, right_end, several) } else { "e" };
                        let ending = if ending.is_empty() { "e" } else { ending };
                        out.push_str(&(ordinal(r, digits, ending) + &join + &ordinal(r, right, ending)));
                        return Some(right_end); // the period ends the sentence as before
                    }
                }
                let after = right_end + 1;
                let of_law = t.at(right_end) == b'.' && law_follows(t, i, after);
                let silent = ordinal_period(t, i, after).filter(|_| t.at(right_end) == b'.');
                // Odredbe čl. 5–7. Zakona o radu; Vidi članke 5-7.
                let named = || {
                    numbered_label(t, i).is_some_and(|label| {
                        !counts_labels(t, &label, true, true) && !is_behind_plain_number(t, i, &label)
                    })
                };
                if !dotted
                    && (of_law || silent.is_some() && is_article(right) && named())
                    && let Some(ending) = label_ending(t, i, after, true)
                {
                    out.push_str(&(ordinal(r, digits, ending) + &join + &ordinal(r, right, ending)));
                    return Some(right_end + usize::from(of_law || silent == Some(true)));
                }
                if dotted {
                    // At the end of a sentence too: Vidi članke 8. i 9.
                    if t.at(right_end) == b'.'
                        && !t.is_digit(right_end + 1)
                        && let Some(ending) = label_ending(t, i, right_end + 1, true)
                    {
                        out.push_str(&(ordinal(r, digits, ending) + &join + &ordinal(r, right, ending)));
                        return Some(right_end + usize::from(of_law || silent == Some(true)));
                    }
                    return None;
                }
            }
            if matches!(t.at(end), b'.' | b',') || t.is_separator_between_digits(right_end) {
                return None;
            }
            let mut left_words = r.number_to_words(digits);
            // 5-10%-tna otopina
            if let Some((word, stop)) = percent_adjective(t, right_end) {
                let right_words = r.number_to_words(right);
                out.push_str(&(compound(&left_words, &word) + &join + &compound(&right_words, &word)));
                return Some(stop);
            }
            if let Some((unit, unit_end, scale)) = unit_at(t, right_end) {
                one_before_sign(&mut left_words, unit, governor);
                out.push_str(&(left_words + &join + &count(r, right, unit, scale, governor)));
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
                out.push_str(&(compound(&left_words, &word) + &join + &compound(&right_words, &word)));
                return Some(stop);
            }
            agree(t, i, right_end, &mut left_words);
            agree(t, i, right_end, &mut right_words);
            let noun = noun_after(right_end).unwrap_or_default();
            one_of_range(&mut left_words, right, governor, object_before(t, i), &noun);
            out.push_str(&(left_words + &join + &right_words));
            return Some(right_end);
        }
    }

    // U članku 5. Zakona o radu: the capital begins no sentence. Prema članku 5.,
    // radnik: neither does the comma. Vidi članak 5.: the end of the sentence
    if !in_range && t.at(end) == b'.' {
        let of_law = law_follows(t, i, end + 1).then(|| label_ending(t, i, end + 1, false)).flatten();
        if let Some((ending, stop)) = of_law.map(|ending| (ending, end + 1)).or_else(|| label_at_end(r, t, i, end)) {
            out.push_str(&ordinal(r, digits, ending));
            return Some(stop);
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
        for spaced in [true, false] {
            let mut pos = end;
            let mut joined = digits.to_owned();
            let mut group_count = 0;
            while group_count < 8 {
                // (by one blank: with two or a tab it is another item of a screen reader or
                // another cell, stupac 2   350, and was dvije tisuće tristo pedeset until
                // 2026-12-29; ISSUES.md I-268)
                let next = pos + 1;
                let separated = t.at(pos) == if spaced { b' ' } else { b'.' };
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
            // (a digit before the word before is that of another number: Od 5 000 do 10 000
            // kuna, Između 500 i 1 000; ISSUES.md I-303. No telephone number with its country
            // is as short and as round as +10 000 ljudi: +385 112, +385 193)
            let phone = TELEPHONE.contains(&prev)
                || if prev.is_empty() {
                    before.is_ascii_digit()
                        || matches!(before, b')' | b'/')
                        || before == b'+' && (joined.len() > 6 || !joined.ends_with("000"))
                } else {
                    last_digit(prev).is_ascii_digit()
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
                || t.is_colon_in_number(pos)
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
                (count(r, &joined, unit, scale, governor), unit_end)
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
    if end - i <= 4 && (!t.after_letter(i) || t.is_multiplied(i)) && end < length {
        let cardinal = r.number_to_words(digits);
        if let Some(stop) = times_at(t, end) {
            out.push_str(&if digits == "1" { "jedanput".to_owned() } else { format!("{cardinal} puta") });
            return Some(stop);
        }
        if let Some((words, stop)) = with_ending(r, t, digits, end) {
            out.push_str(&words);
            return Some(stop);
        }
        if let Some((word, stop)) = compound_word(t, end) {
            out.push_str(&compound(&cardinal, &word));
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
            if let Some((word, stop)) = percent_adjective(t, fraction_end) {
                out.push_str(&format!("{words} {word}"));
                return Some(stop);
            }
            out.push_str(&format!("{words} {}{scale}", unit.genitive_singular));
            return Some(unit_end);
        }
    }

    if let Some((word, stop)) = percent_adjective(t, end) {
        out.push_str(&compound(&r.number_to_words(digits), &word));
        return Some(stop);
    }

    // A whole number with a unit's sign: 1 € jedan euro, 2 € dva eura, 5 °C
    // pet stupnjeva Celzija, 1 % jedan posto
    if !t.is_separator_between_digits(end)
        && let Some((unit, unit_end, scale)) = unit_at(t, end)
    {
        out.push_str(&count(r, digits, unit, scale, governor));
        return Some(unit_end);
    }
    None
}

/// How Croatian reads numbers, as the number converter asks.
pub(crate) struct Numbers;

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn units(&self) -> &'static [Unit; 4] {
        &UNITS
    }

    fn home_country(&self) -> &'static str {
        "385"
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

    fn write_out<'a>(&self, r: &NumberReader, text: &'a str) -> Cow<'a, str> {
        let and_then = |text: Cow<'a, str>, next: &dyn Fn(&str) -> Option<String>| match next(&text) {
            Some(changed) => Cow::Owned(changed),
            None => text,
        };
        let changed = |text: Cow<str>| match text {
            Cow::Owned(text) => Some(text),
            Cow::Borrowed(_) => None,
        };
        let text = roman::centuries(text, &CENTURIES);
        // (čl. 28. st. IV. is a paragraph once it is st. 4.)
        let text = and_then(text, &|text| changed(roman::numerals(r, text, &ROMANS)));
        let text = and_then(text, &|text| changed(write_out_centuries(text)));
        and_then(text, &|text| changed(written_out::write_out(text, &TITLES)))
    }

    fn is_command(&self, t: Text, start: usize, next: usize) -> bool {
        // (a year is no step, početka 2012. vrati, nor is an article, u točki 2.
        // navodite)
        let prev = latin(&t.prev_word(start).word);
        t.digits_end(start) - start <= 2
            && !label(&prev).is_some_and(|ending| !["i", "a", "o"].contains(&ending))
            && is_command(&prev, &latin(t.next_word(next).word))
    }

    fn range_words(&self) -> Option<&'static RangeWords> {
        Some(&RANGES)
    }

    fn sign_words(&self) -> Option<&'static SignWords> {
        Some(&SIGNS)
    }

    fn write_metres<'a>(&self, text: &'a str) -> Cow<'a, str> {
        metres::write_out(text, "kubičn")
    }

    /// pet do deset eura, jedan zarez pet do dva eura.
    fn currency_range(&self, r: &NumberReader, t: Text, start: usize, range: &PriceRange) -> Option<String> {
        let number = |(whole, fraction): (&str, Option<&str>)| match fraction {
            Some(fraction) => decimal(r, whole, fraction),
            None => r.number_to_words(whole),
        };
        let right = match range.right {
            (_, Some(_)) => format!("{} {}", number(range.right), range.unit.genitive_singular),
            (whole, None) => count(r, whole, range.unit, "", &governor_at(t, start)),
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

    fn currency_amount(&self, r: &NumberReader, t: Text, start: usize, whole: &str, unit: &Unit) -> String {
        count(r, whole, unit, "", &governor_at(t, start))
    }

    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String {
        decimal(r, whole, fraction)
    }
}
