//! Slovenian numerals in a sentence: the agreement of a number with what it
//! counts, ordinals, dates, the hours, ranges and the nouns of the unit signs.
//!
//! Sources: Slovenski pravopis 2001 and SSKJ² (Fran), Pravopis 8.0, the
//! Jezikovna svetovalnica; the word lists are the commonest of Sloleks 3.1,
//! and the rules were measured on the corpus SUK 1.1.

use super::nouns::{NounA, is_neuter_noun_o, noun_a_kind};
use super::readings;
use crate::text::numbers::NumberReader;
use crate::text::numbers::scan::{
    ChainLink, Decimal, DecimalRange, Link, Next, OrdinalChain, Out, Prev, Text, Unit, UnitAt, UnitRange, is_year,
    join_parts, last_digit, last_token, ones_alone, part_break, read_glued_minus, say, small_value, strip_zeros,
};
use crate::text::numbers::signs::SignWords;
use crate::text::numbers::spacing::RangeWords;
use std::borrow::Cow;

/// The case a number with a unit's sign is in, by the preposition before it
/// (do petih odstotkov, pri eni stopinji, z dvema evroma, k petim evrom) or
/// its place as an object (za tri evre).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Case {
    Nominative,
    Accusative,
    Genitive,
    Dative,
    Locative,
    Instrumental,
}

// The prepositions that govern a case (SSKJ², Slovenski pravopis 2001),
// shared by the agreement of 1 to 4, of 5 and above, and of the ordinals
const WITH_GENITIVE: &[&str] = &[
    "od", "do", "iz", "brez", "zaradi", "okoli", "okrog", "blizu", "izmed", "izpod", "izza", "razen", "sredi", "glede",
    "mimo", "poleg", "znotraj", "zunaj", "starosti",
];
const WITH_LOCATIVE: &[&str] = &["v", "na", "o", "ob", "pri", "po"];
const WITH_INSTRUMENTAL: &[&str] = &["z", "s", "pred", "med", "nad", "pod", "za"];
// (h stands only before k and g, which no number begins with: 8 h 30 min)
const WITH_DATIVE: &[&str] = &["k", "proti", "kljub"];

/// Whether a word is a preposition or a conjunction, which is no name with its capital.
pub(crate) fn is_preposition(word: &str) -> bool {
    [WITH_GENITIVE, WITH_LOCATIVE, WITH_INSTRUMENTAL, WITH_DATIVE, &["in", "a", "skozi", "čez"]]
        .iter()
        .any(|words| words.contains(&word))
}

/// The words after which a number counts nothing (2 plus 2, 2 je sodo), and
/// the commonest verbs.
#[rustfmt::skip]
const NOT_COUNTED: &[&str] = &[
    // Function words and adverbs
    "tudi", "pri", "ali", "vse", "zaradi", "proti", "glede", "niti", "vsi", "okoli", "lani",
    "šele", "nikoli", "hkrati", "skozi", "zlasti", "drugače", "bolje", "pozneje", "kasneje",
    "vendarle", "kajti", "sredi", "kje", "radi", "nekateri", "kateri", "katere", "kakor", "meni",
    "plus", "minus", "deljeno",     // 2 plus 2
    "sebi", "sebe", "mene", "nje", "tri", "štiri", "dve", "obe", "dva", "ena", "bodisi", "jutri", "potem",
    "kot", "ker", "pod", "nad", "pred", "med", "brez", "sem", "smo", "bom", "nam", "vam", "jih", "jim",
    "tem", "teh", "kar", "kaj", "kdo", "kako", "ter", "bodo", "krat", "lahko", "tako", "zato", "samo",
    "zelo", "malo", "veliko", "dobro", "hitro", "vedno", "nato", "danes", "tisoč",
    // The commonest verbs
    "bili", "bile", "biti", "boste", "ste", "imeli", "imate", "ima", "imajo", "morali", "začeli", "dobili",
    "gre", "pravi", "more", "kaže", "zdi", "želi", "prišli", "pride", "deluje", "piše",
    "živi", "začne", "govori", "potrebuje", "zgodi", "daje", "sme", "pove", "postane", "vidi",
    "sodi", "pričakuje", "vsebuje", "drži", "dobi", "pomeni",
];

/// The feminine i-stems, the commonest of Sloleks (without -ost, -tev),
/// singular and plural: their consonant and their -i look masculine.
#[rustfmt::skip]
const FEMININE_I: &[&str] = &[
    "stvar", "oblast", "žival", "pesem", "napoved", "misel", "jed", "bolezen", "luč", "kazen", "snov",
    "stran", "pot", "vez", "reč", "skrb", "moč", "cev", "sled", "smet", "zamisel", "raven", "smuč",
    "strast", "laž", "vas", "plesen", "pripoved", "prepoved", "kokoš", "uš", "plat", "dlan", "plast",
    "smer", "korist", "odpoved", "klet", "smrt", "noč", "plavut", "kopel", "vajet", "klop", "izpoved",
    "vest", "obrt", "peč", "vrzel", "bojazen", "miš", "rast", "past", "pošast", "četrt", "zapoved",
    "obrv", "ljubezen", "pomoč", "pamet", "sol", "vrv", "zver", "gos", "utež", "vzmet", "dlesen",
    "pešpot", "piščal", "zvrst", "perut", "čeljust", "kap", "pest", "prikazen", "gred", "nit", "pomlad",
    "predjed", "basen", "kad", "jesen", "posest", "čast", "zmrzal", "prst", "povest", "zavest", "mast",
    "podstran", "kost",
    "stvari", "oblasti", "živali", "pesmi", "napovedi", "misli", "jedi", "bolezni", "luči", "kazni",
    "snovi", "strani", "poti", "vezi", "reči", "skrbi", "moči", "cevi", "sledi", "smeti", "zamisli",
    "ravni", "smuči", "strasti", "laži", "vasi", "plesni", "pripovedi", "prepovedi", "kokoši", "uši",
    "plati", "dlani", "plasti", "smeri", "koristi", "odpovedi", "kleti", "smrti", "noči", "plavuti",
    "kopeli", "vajeti", "klopi", "izpovedi", "vesti", "obrti", "peči", "vrzeli", "bojazni", "miši",
    "rasti", "pasti", "pošasti", "četrti", "zapovedi", "obrvi", "ljubezni", "pomoči", "pameti", "soli",
    "vrvi", "zveri", "gosi", "uteži", "vzmeti", "dlesni", "pešpoti", "piščali", "zvrsti", "peruti",
    "čeljusti", "kapi", "pesti", "prikazni", "gredi", "niti", "pomladi", "predjedi", "basni", "kadi",
    "jeseni", "posesti", "časti", "zmrzali", "prsti", "povesti", "zavesti", "masti", "podstrani", "kosti",
    "oči", "prsi", "sani", "jasli",
];

// Units written as abbreviations, by the gender of their noun: kilogram,
// meter, liter, megabajt, herc, vat are masculine, minuta, ura, sekunda,
// tona feminine (SSKJ²). Compared in small letters (MB, kW).
#[rustfmt::skip]
const MASCULINE_UNITS: &[&str] = &[
    "m", "mikro", "cm", "mm", "dm", "km", "kg", "g", "dag", "mg", "l", "dl", "cl", "ml", "hl", "kb", "mb", "gb", "tb", "pb",
    "hz", "khz", "mhz", "ghz", "w", "kw", "mw", "kwh", "mwh", "bar", "mbar", "px", "dpi", "fps", "bit", "bajt",
    "tisoč", "mio", "eur",
];
const FEMININE_UNITS: &[&str] = &["h", "min", "t", "s", "sek", "ms"];

/// Whether the s behind a number is the preposition and no seconds: soba za 2 s
/// teraso, 2:1 s 10 igralci. A number or a word in the instrumental follows it
/// (ISSUES.md I-180).
fn is_preposition_s(t: Text, unit: &Next) -> bool {
    let behind = t.next_word(unit.end);
    let word = behind.word.to_lowercase();
    let word = word.as_str();
    unit.word == "s"
        && behind.begin > unit.end
        && (t.is_digit(behind.begin)
            || word.len() > 2
                && !NOT_COUNTED.contains(&word)
                && !["potem", "nato", "zatem", "toliko", "skupno", "neprekinjeno", "približno"].contains(&word)
                && ["om", "em", "im", "imi", "ami", "ema", "ama", "oma", "o"].iter().any(|tail| word.ends_with(tail)))
}

/// The form of 1 and 2 before an abbreviated unit, in the case of the preposition: od ene
/// min, za eno min, z dvema kg (SP 2001 èn, dvá; ISSUES.md I-183). 3 and above keep the
/// plain form (do pet kg).
fn before_unit(case: Case, one: bool, feminine: bool) -> &'static str {
    match (one, case) {
        (true, Case::Nominative) => {
            if feminine {
                "ena"
            } else {
                "en"
            }
        }
        (true, Case::Accusative) => {
            if feminine {
                "eno"
            } else {
                "en"
            }
        }
        (true, Case::Genitive) => {
            if feminine {
                "ene"
            } else {
                "enega"
            }
        }
        (true, Case::Dative) => {
            if feminine {
                "eni"
            } else {
                "enemu"
            }
        }
        (true, Case::Locative) => {
            if feminine {
                "eni"
            } else {
                "enem"
            }
        }
        (true, Case::Instrumental) => {
            if feminine {
                "eno"
            } else {
                "enim"
            }
        }
        (false, Case::Nominative | Case::Accusative) => {
            if feminine {
                "dve"
            } else {
                "dva"
            }
        }
        (false, Case::Genitive | Case::Locative) => "dveh",
        (false, _) => "dvema",
    }
}

/// Whether a noun in -e behind a 1 is neuter, eno polje, and not the genitive of a
/// feminine one, cena ene ure (Sloleks 3.1; ISSUES.md I-177). A soft adjective has the
/// gender of what follows it: eno rdeče jabolko.
fn is_neuter_e(next: &str, following: &str) -> bool {
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "dete", "dekle", "ime", "breme", "pleme", "seme", "vreme", "dopoldne", "popoldne", "tele", "žrebe", "prase",
        "živinče",
    ];
    #[rustfmt::skip]
    const FEMININE: &[&str] = &[
        "prodaje", "meje", "proizvodnje", "volje", "gradnje", "stopnje", "zakonodaje", "vožnje", "postaje", "oddaje",
        "zemlje", "seje", "vzgoje", "želje", "kampanje", "plošče", "izdaje", "nedelje", "ladje", "kuhinje", "turneje",
        "ideje", "postelje", "razdalje", "izgradnje", "hoje", "izkušnje", "ograje", "vaje", "grožnje", "preizkušnje",
        "prvakinje", "medalje", "stopinje", "sence", "potrošnje", "luknje", "province", "prošnje", "veje", "večerje",
        "motnje", "nadgradnje", "punce", "gospodinje", "vstaje", "županje", "odeje", "srajce", "lobanje", "skorje",
        "mošeje", "novogradnje", "junakinje",
    ];
    let soft = ["je", "šče", "ce"].iter().any(|tail| next.ends_with(tail))
        && !["ije", "ice", "ence", "ance"].iter().any(|tail| next.ends_with(tail))
        && !FEMININE.contains(&next);
    let adjective = ["če", "že", "še"].iter().any(|tail| next.ends_with(tail))
        && following.len() > 2
        && (following.ends_with('o') || is_neuter_e(following, ""));
    soft || adjective || NOUNS.contains(&next)
}

/// The preposition before the counted phrases that end at `end` and that a conjunction
/// joins to this one: z 2 vrsticama in 3 stolpci (ISSUES.md I-175).
fn governing_before(t: Text, mut end: usize) -> Option<String> {
    for _ in 0..4 {
        let number = t.counted_before(end)?;
        let before = t.prev_word(number);
        let word = before.word.as_str();
        if ["in", "ali", "ter"].contains(&word) {
            end = before.begin;
        } else if word.is_empty() && t.has_before(before.end, ",") {
            end = before.end - 1;
        } else {
            let prepositions = [WITH_GENITIVE, WITH_LOCATIVE, WITH_INSTRUMENTAL, WITH_DATIVE];
            return prepositions.iter().any(|words| words.contains(&word)).then(|| word.to_owned());
        }
    }
    None
}

/// What has a number of two parts, a section or a mark, by the stems of the
/// words: slika 3.4., v poglavju 6.1. (ISSUES.md I-142). Not dela, which is also
/// a verb, nor primer, for na primer 5.3.
#[rustfmt::skip]
const DECIMAL_LABELS: &[&str] = &[
    "poglavj", "podpoglavj", "razdelek", "razdelk", "odstavek", "odstavk", "člen", "točk", "slik", "tabel",
    "preglednic", "primeru", "enačb", "formul", "grafikon", "diagram", "prilog", "sekcij", "delu", "del",
];

/// What is measured, whose number may also stand behind a copula: Ocena je 4.5.
#[rustfmt::skip]
const MEASURES: &[&str] = &[
    "ocen", "povprečj", "indeks", "koeficient", "faktor", "razmerj", "vrednost", "magnitud", "temperatur", "različic",
    "verzij",
];

/// The commands to one person that begin a step in instructions. None is
/// spelled like a noun as frequent (not odgovori, the answers).
#[rustfmt::skip]
const COMMANDS: &[&str] = &[
    "odpri", "zapri", "klikni", "tapni", "pritisni", "izberi", "vnesi", "vpiši", "vtipkaj", "napiši", "preberi",
    "poglej", "poišči", "prenesi", "naloži", "namesti", "zaženi", "ustavi", "vklopi", "izklopi", "nastavi", "shrani",
    "izbriši", "odstrani", "dodaj", "vstavi", "prilepi", "kopiraj", "premakni", "pošlji", "natisni", "preveri",
    "potrdi", "poveži", "priključi", "počakaj", "ponovi", "pojdi", "vzemi", "premešaj", "nalij", "nariši", "izračunaj",
    "obkroži", "podčrtaj", "dopolni", "reši", "razloži", "opiši", "primerjaj", "označi", "spremeni", "posodobi",
];

/// The words that join two ordinals of one phrase.
const JOINING: &[&str] = &["in", "ali", "ter", "oziroma", "do", "pa"];

const MONTHS_GENITIVE: [&str; 12] = [
    "januarja",
    "februarja",
    "marca",
    "aprila",
    "maja",
    "junija",
    "julija",
    "avgusta",
    "septembra",
    "oktobra",
    "novembra",
    "decembra",
];

/// The hours after ob, in the locative plural (SP 2001 pét: "priti ob petih
/// |ob 5. uri; ob 5h; ob 5.00; ob 17. uri; ob 17h; ob 17.00|"; SSKJ² "vstajati
/// ob petih zjutraj"), when no form of ura follows: before one the hour is
/// the ordinal (`hour_ordinal_ending()`).
#[rustfmt::skip]
const HOURS_LOCATIVE: [&str; 25] = [
    "", "enih", "dveh", "treh", "štirih", "petih", "šestih", "sedmih", "osmih", "devetih", "desetih",
    "enajstih", "dvanajstih", "trinajstih", "štirinajstih", "petnajstih", "šestnajstih", "sedemnajstih",
    "osemnajstih", "devetnajstih", "dvajsetih", "enaindvajsetih", "dvaindvajsetih", "triindvajsetih",
    "štiriindvajsetih",
];

fn hour_locative(value: i64) -> &'static str {
    usize::try_from(value).ok().and_then(|hour| HOURS_LOCATIVE.get(hour)).copied().unwrap_or("")
}

/// The singular forms of ura a clock time can be written before (ob 10:00
/// uri, do 17:00 ure, pred 10:00 uro).
const URA_FORMS: &[&str] = &["ura", "ure", "uri", "uro"];

/// The end of a whole hour written as a clock time at `pos` (10:00, 17.00,
/// 24:00: one or two digits of 1 to 24, a colon or a period and 00), or
/// nothing.
fn whole_hour_end(t: Text, pos: usize) -> Option<usize> {
    let end = t.digits_end(pos);
    let value = small_value(t.str(pos, end));
    let stop = end + 3;
    let whole = (1..=2).contains(&(end - pos))
        && (1..=24).contains(&value)
        && matches!(t.at(end), b':' | b'.')
        && t.has(end + 1, "00")
        && !t.is_digit(stop)
        && !t.is_colon_in_number(stop)
        && !(t.at(stop) == b'.' && t.is_digit(stop + 1));
    whole.then_some(stop)
}

/// The form of ura written right after the clock time ending at `after`,
/// with its end: ob 10:00 uri, do 17:00 ure.
fn ura_after<'a>(t: Text<'a>, after: usize) -> Option<Next<'a>> {
    let next = t.next_word(after);
    (next.begin > after && next.lowercase && URA_FORMS.contains(&next.word)).then_some(next)
}

/// The ordinal's ending of a whole hour ending at `after` (after the word
/// `prev`) when a form of ura follows: ob 10:00 uri is ob deseti uri, do
/// 17:00 ure do sedemnajste ure, pred 10:00 uro pred deseto uro (a Slovenian
/// listener's report of 2026-11-24: ob desetih is the hour without uri, the
/// ordinal with it; SSKJ² úra "sonce vzide ob peti uri [5. uri]", "vstajati
/// pred šesto (uro)"; the Jezikovna svetovalnica, "Pomen nadpisanega simbola
/// h", 2021: "Dobiva se ob osmi uri – Dobiva se ob 8. uri"). An hour joined
/// by a dash, do, in, ali, oziroma or ter to another whole hour before ura
/// takes the other's ending: od 8:00 do 16:00 ure is od osme do šestnajste
/// ure, ob 10:00 in 11:00 uri ob deseti in enajsti uri (SSKJ² "popoldne bom
/// doma med tretjo in četrto (uro)").
fn hour_ordinal_ending(t: Text, prev: &str, after: usize) -> Option<&'static str> {
    let ending = |prev: &str, ura: &Next| ordinal_ending(prev, ura.word, lowercase_word(&t.next_word(ura.end)));
    if let Some(ura) = ura_after(t, after) {
        return Some(ending(prev, &ura));
    }
    let (link, second) = if let Some(second) = t.behind_dash(after) {
        ("", second)
    } else {
        let word = t.next_word(after);
        if !(word.begin > after && word.lowercase && ["do", "in", "ali", "oziroma", "ter"].contains(&word.word)) {
            return None;
        }
        (word.word, t.skip_spaces(word.end))
    };
    if !t.is_digit(second) {
        return None;
    }
    let second_end = whole_hour_end(t, second)?;
    ura_after(t, second_end).map(|ura| ending(link, &ura))
}

/// The minutes after an hour read as the ordinal before ura, in the
/// nominative whatever the preposition: ob 10:30 uri is ob deseti uri in
/// trideset minut, ob 11:02 uri ob enajsti uri in dve minuti (SP 2001 úra
/// "začetek predstave ob dvajseti uri in dvajset minut ‹20.20›"; the Jezikovna
/// svetovalnica, "Ujemanje: ure in minute v priredno zloženi besedni zvezi",
/// 2021: "ob 11.02 ... ob enajsti uri / enajstih in dve minuti", "ob 21. uri
/// in 15 minut"; "Zapis nepolne oz. necele ure", 2016: ob 8.30 "ob osmi uri in
/// trideset minut").
fn minutes_words(r: &NumberReader, minutes: &str) -> String {
    let clean = strip_zeros(minutes);
    let mut words = r.number_to_words(clean);
    feminine_two(&mut words);
    words += match last_digit(clean) {
        _ if !ones_alone(clean) => " minut",
        b'1' => " minuta",
        b'2' => " minuti",
        b'3' | b'4' => " minute",
        _ => " minut",
    };
    words
}

/// A clock time at `i` (hours ending at `end`, `minutes` two digits, the time
/// ending at `after`) before a form of ura: a whole hour is the ordinal
/// (deseti, with the ura left in the text), any other the ordinal, the ura
/// and the minutes (deseti uri in trideset minut, the ura consumed). The right
/// side of a range (`in_range`) has the case that the form of ura shows: od
/// 18:30-19:30 ure. Writes the words and returns the end of what it read.
fn hour_before_ura(
    r: &NumberReader,
    t: Text,
    (i, end, after): (usize, usize, usize),
    minutes: &str,
    prev: &str,
    in_range: bool,
    out: &mut Out,
) -> Option<usize> {
    let digits = t.str(i, end);
    if !(1..=24).contains(&small_value(digits)) {
        return None;
    }
    if minutes == "00" {
        let ending = hour_ordinal_ending(t, prev, after)?;
        out.push_str(&ordinal(r, digits, ending));
        return Some(after);
    }
    let ura = ura_after(t, after).filter(|_| small_value(digits) < 24)?;
    let prev = match ura.word {
        "ure" if in_range => "do",
        "uri" if in_range => "ob",
        "uro" if in_range => "med",
        _ => prev,
    };
    let ending = ordinal_ending(prev, ura.word, lowercase_word(&t.next_word(ura.end)));
    out.push_str(&format!("{} {} in {}", ordinal(r, digits, ending), ura.word, minutes_words(r, minutes)));
    Some(ura.end)
}

/// How a clock time is read after a preposition when no form of ura follows
/// it (a Slovenian listener's answers of 2026-11-24: ob 8:30 is ob osmih
/// trideset, do 17:00 do sedemnajste, pred 10:00 pred deseto).
#[derive(Clone, Copy, PartialEq, Eq)]
enum HourAfter {
    /// The cardinal in the locative after ob (ob desetih, and with minutes ob
    /// osmih trideset: the Jezikovna svetovalnica, "Zapis nepolne oz. necele
    /// ure", 2016: ob 8.30 "manj formalno pa 'ob osmih trideset'").
    Ob,
    /// The cardinal in the genitive after okoli and okrog, and on both sides
    /// of a range with minutes (od osmih trideset do šestnajstih)
    /// (SP 2001 okóli "priti ~ desetih"; SSKJ² okóli "pride okoli desetih,
    /// desete (ure)", okróg "pride okrog enajstih, enajste (ure)"). The forms
    /// are those of the locative: desetih, dveh, enih.
    About,
    /// The feminine ordinal of the left-out ura after do, as after od (do
    /// sedemnajste), but minutes under ten as the clock reads them: do 17:05
    /// do sedemnajste nič pet (the listener's second answers of 2026-11-24,
    /// question 6; od, pred, po and med keep "in pet minut" until the
    /// listener is asked about them, the maintainer's decision).
    Until,
    /// The feminine ordinal of the left-out ura with this ending: "e" after od (od osme), "O" after pred and med
    /// (pred deseto, med osmo in deseto), "i" after po (po deseti). SSKJ²
    /// úra "vstajati pred šesto (uro); med tretjo in četrto (uro)", drúgi
    /// "upam, da pride po drugi (uri)"; SP 2001 the nouns of the hours,
    /// deséta "poklicati po ~i |po 10. uri|", ôsma "priti pred ~o |pred 8.
    /// uro|", dvájseta "čakati do ~e |do 20. ure|", trinájsta "delati do ~e
    /// |do 13. ure|"; the Jezikovna svetovalnica, "Kako je prav: med enajsto
    /// in »prvo« ali »eno« uro?" (Dobrovoljc 2017: "deseta ura > deseta ...
    /// posamostaljene glavne števnike le ob predlogu ob") and "Pomen
    /// nadpisanega simbola h" (Dobrovoljc 2021: "Kosili smo med petnajsto in
    /// šestnajsto, pred devetnajsto pa smo odšli v mesto").
    Ordinal(&'static str),
}

/// The reading of a clock time after the word `prev` with no ura after it.
/// Not after proti or za, for which no dictionary gives the hour.
fn hour_after(prev: &str) -> Option<HourAfter> {
    match prev {
        "ob" => Some(HourAfter::Ob),
        "okoli" | "okrog" => Some(HourAfter::About),
        "do" => Some(HourAfter::Until),
        "od" => Some(HourAfter::Ordinal("e")),
        "pred" | "med" => Some(HourAfter::Ordinal("O")),
        "po" => Some(HourAfter::Ordinal("i")),
        _ => None,
    }
}

/// A clock time at `pos` without seconds: one or two digits of the hours, a
/// colon or a period, two of the minutes (24 only with 00), and no more
/// digits, colon or decimal after it (ob 8:30, do 17.00, 24:00; not 8:30:15,
/// 8.30.5, 8.00,5). The end, the hours and the minutes.
fn clock_time_at<'a>(t: Text<'a>, pos: usize) -> Option<(usize, &'a str, &'a str)> {
    let end = t.digits_end(pos);
    if !(1..=2).contains(&(end - pos)) || !matches!(t.at(end), b':' | b'.') || t.digits_end(end + 1) != end + 3 {
        return None;
    }
    let (hours, minutes, stop) = (t.str(pos, end), t.str(end + 1, end + 3), end + 3);
    let (hh, mm) = (small_value(hours), small_value(minutes));
    let whole = (1..=24).contains(&hh)
        && mm <= 59
        && (hh < 24 || mm == 0)
        && !t.is_colon_in_number(stop)
        && !(matches!(t.at(stop), b'.' | b',') && t.is_digit(stop + 1));
    whole.then_some((stop, hours, minutes))
}

/// The units whose number behind a preposition of time is a decimal in a range.
#[rustfmt::skip]
const MEASURE_UNITS: &[&str] = &[
    "m", "cm", "mm", "km", "kg", "g", "mg", "dag", "l", "dl", "ml", "ha", "eur", "mio", "mrd", "t", "kw", "kwh", "mw",
    "mmol", "m2", "m3", "m²", "m³", "km2", "km²", "ghz", "mhz", "khz", "gb", "mb", "tb", "v", "bar", "sek", "ms",
];

/// Whether a unit stands behind a number that ends at `pos`: 1.50-2.50 m, 1.50-2.50
/// evra.
fn is_measured(t: Text, pos: usize) -> bool {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "evr", "dolar", "metr", "kilometr", "centimetr", "milimetr", "litr", "gram", "kilogram", "miligram", "ton",
        "hektar", "odstotk", "stopinj", "točk", "milijon", "milijard", "tisoč", "bar", "volt", "sekund", "minut",
        "kvadratn", "kubičn", "promil",
    ];
    // (the preposition v: od 8.00-16.00 v knjižnici)
    let unit = t.next_word(pos).word;
    let unit = if unit == "v" { String::new() } else { unit.to_ascii_lowercase() };
    let in_words = |stem: &&str| {
        unit.strip_prefix(*stem).is_some_and(|end| ["", "a", "e", "i", "o", "ov", "ja", "jev", "ih"].contains(&end))
    };
    MEASURE_UNITS.contains(&unit.as_str()) || STEMS.iter().any(in_words) || unit_at(t, pos).is_some()
}

/// Whether a clock time ends at `pos` (8:30 or 16.00 before " do"), so that
/// the time after the word that follows is the other side of a range.
fn time_ends_at(t: Text, pos: usize) -> bool {
    pos >= 4
        && t.is_digit(pos - 1)
        && t.is_digit(pos - 2)
        && matches!(t.at(pos - 3), b':' | b'.')
        && t.is_digit(pos - 4)
}

/// The minutes after an hour said without ura: under ten with in and their
/// noun (ob 8:05 ob osmih in pet minut, ob 12:02 ob dvanajstih in dve minuti;
/// a Slovenian listener's answer of 2026-11-24, second round; the Jezikovna
/// svetovalnica, "Zapis nepolne oz. necele ure", 2016: "ob osmih in trideset
/// minut"), from ten on, and after do (`clock_minutes`) also under ten, as the
/// clock reads them, after the short pause of a clock time (ob osmih trideset,
/// do sedemnajste trideset, do sedemnajste nič pet: the listener's second
/// answers, question 6).
fn hour_with_minutes(r: &NumberReader, hour: String, minutes: &str, clock_minutes: bool) -> String {
    if minutes == "00" {
        return hour;
    }
    if small_value(minutes) < 10 && !clock_minutes {
        return format!("{hour} in {}", minutes_words(r, minutes));
    }
    let mut part = r.digit_group_to_words(minutes);
    feminine_two(&mut part);
    join_parts([hour, part])
}

/// The words of a clock time read as `reading` says, the minutes by
/// `hour_with_minutes()`: ob 8:30 ob osmih trideset, okoli 10:30 okoli
/// desetih trideset, do 17:30 do sedemnajste trideset, pred 10:30 pred deseto
/// trideset (the listener's answer for do 17:30; the other prepositions by
/// the same pattern), do 17:05 do sedemnajste nič pet. One o'clock as an
/// ordinal is the feminine one, ene, eni, eno (Dobrovoljc 2017: "med (pol)
/// eno in drugo; med dvanajsto in (pol) eno", prva "neprimeren"; SSKJ² úra
/// "čas od polnoči do ene").
fn hour_words(r: &NumberReader, reading: HourAfter, hours: &str, minutes: &str) -> String {
    let ordinal_ending = match reading {
        HourAfter::Until => Some("e"),
        HourAfter::Ordinal(ending) => Some(ending),
        HourAfter::Ob | HourAfter::About => None,
    };
    let hour = match ordinal_ending {
        None => hour_locative(small_value(hours)).to_owned(),
        Some(ending) => match (small_value(hours), ending) {
            (1, "e") => "ene".to_owned(),
            (1, "i") => "eni".to_owned(),
            (1, _) => "eno".to_owned(),
            _ => ordinal(r, hours, ending),
        },
    };
    hour_with_minutes(r, hour, minutes, reading == HourAfter::Until)
}

/// A clock time at `i` after a preposition of time, with no ura after it or
/// after a time joined to it (those are `hour_before_ura()`'s): ob 8:30 ob
/// osmih trideset, okoli 10:00 okoli desetih, do 17:00 do sedemnajste, pred
/// 10:00 pred deseto, do 17:30 do sedemnajste trideset (a Slovenian
/// listener's answers of 2026-11-24, both rounds; see `HourAfter`). In a
/// range by a dash or do after od both hours are the cardinal in -ih, and
/// after ob where either side has minutes (od 8:30 do 16:00 od osmih
/// trideset do šestnajstih: the listener's answer, "točno je od osmih
/// trideset do šestnajstih"; od 8:00 do 16:30 od osmih do šestnajstih
/// trideset, and od 8:00 do 16:00, od 8:00–16:00 od osmih do šestnajstih:
/// the listener's second answers, questions 3 and 4; SSKJ² ósem "dela od
/// osmih do štirih"). A second whole hour after another preposition and a
/// whole hour is read as after do (ob 8:00 do 9:00 ob osmih do devete, a
/// question for the listener's next round). A time joined by in,
/// ali, oziroma or ter is read as the first (med 8:00 in 10:00 med osmo in
/// deseto, ob 10:00 in 11:00 ob desetih in enajstih). Nothing before a
/// unit's sign, where a clock time stands before `prev` (8:30 do 16:00: the
/// right side of a range), or where a period, a possible month and another
/// period make it a date after any word but ob (do 5.11.). Writes the words
/// and returns the end of what it read.
fn hour_after_preposition(r: &NumberReader, t: Text, i: usize, prev: &Prev, out: &mut Out) -> Option<usize> {
    let reading = hour_after(&prev.word)?;
    let (after, hours, minutes) = clock_time_at(t, i)?;
    if time_ends_at(t, prev.ahead)
        || ura_after(t, after).is_some()
        || hour_ordinal_ending(t, &prev.word, after).is_some()
    {
        return None;
    }
    // do 5.11., od 1.12. do 5.12.: the day and the month
    let date_like = |end: usize, minutes: &str| {
        t.at(end - 3) == b'.' && t.at(end) == b'.' && (1..=12).contains(&small_value(minutes))
    };
    if reading != HourAfter::Ob && date_like(after, minutes) {
        return None;
    }
    let mut words = hour_words(r, reading, hours, minutes);
    let mut stop = after;
    // Od 7.30-20. ure, od 8:30-16h: a second hour without minutes
    if let Some(second) = t.behind_dash(after).filter(|_| prev.word == "od") {
        let second_end = t.digits_end(second);
        let bare = t.str(second, second_end);
        let dotted = usize::from(t.at(second_end) == b'.');
        let is_hour = (1..=2).contains(&bare.len())
            && (1..=24).contains(&small_value(bare))
            && !(matches!(t.at(second_end), b'.' | b',' | b':' | b'-' | b'/') && t.is_digit(second_end + 1))
            && ["", "h"].contains(&t.letters_at(second_end))
            && minutes.ends_with(['0', '5'])
            && !is_measured(t, second_end);
        // (od 1.10-15. novembra; Od 7.30-12. in od 13.30: the period is silent)
        let next = t.next_word(second_end + dotted);
        let ura = ura_after(t, second_end + dotted).is_some();
        let of_date = dotted == 1 && (is_month_genitive(next.word) || t.is_digit(next.begin));
        if is_hour && !of_date {
            let first = hour_words(r, HourAfter::About, hours, minutes);
            let right = if ura { ordinal(r, bare, "e") } else { hour_locative(small_value(bare)).to_owned() };
            let stop = second_end + if ura || next.lowercase { dotted } else { 0 };
            out.push_str(&format!("{first} do {right}"));
            return Some(stop);
        }
    }
    let link = if let Some(second) = t.behind_dash(after) {
        // (od 1.50-2.50 m: a unit behind them makes them decimals)
        if t.at(after - 3) == b'.' && clock_time_at(t, second).is_some_and(|(end, ..)| is_measured(t, end)) {
            return None;
        }
        // (med 8:00-10:00: med osmo in deseto)
        Some((if prev.word == "med" { "in" } else { "do" }, second))
    } else {
        let word = t.next_word(after);
        (word.begin > after && word.lowercase && ["do", "in", "ali", "oziroma", "ter"].contains(&word.word))
            .then(|| (word.word, t.skip_spaces(word.end)))
    };
    if let Some((link, second)) = link
        && let Some((second_end, second_hours, second_minutes)) = clock_time_at(t, second)
    {
        // (od 8.20-9.05.: no month 20)
        let dates = (1..=12).contains(&small_value(minutes)) && date_like(second_end, second_minutes);
        if ura_after(t, second_end).is_some() || dates {
            return None;
        }
        let whole_hours = minutes == "00" && second_minutes == "00";
        let second_reading = if link != "do" {
            reading
        } else if prev.word == "od" || (prev.word == "ob" && !whole_hours) {
            // A range after od, and one with minutes after ob: both hours in -ih
            words = hour_words(r, HourAfter::About, hours, minutes);
            HourAfter::About
        } else if whole_hours {
            HourAfter::Ordinal("e")
        } else {
            return None;
        };
        words = format!("{words} {link} {}", hour_words(r, second_reading, second_hours, second_minutes));
        stop = second_end;
    }
    if unit_at(t, stop).is_some() {
        return None;
    }
    out.push_str(&words);
    Some(stop)
}

/// The nouns of the unit signs, in the forms a number asks for (SP 2001
/// odstótek -tka m "pet ~ov ‹5 %›", évro -a m, dólar -ja m, stopínja -e ž
/// "pet stopinj Celzija ‹5 °C›", Célzij -a "37 stopinj ~a").
pub(crate) static UNITS: [Unit; 4] = [
    Unit {
        symbol: "%",
        feminine: false,
        singular: "odstotek",
        dual: "odstotka",
        plural: "odstotki",
        accusative_plural: "odstotke",
        genitive_plural: "odstotkov",
        genitive_singular: "odstotka",
        accusative_singular: "odstotek",
        dative_singular: "odstotku",
        instrumental_singular: "odstotkom",
        dual_dative: "odstotkoma",
        plural_dative: "odstotkom",
        plural_locative: "odstotkih",
        plural_instrumental: "odstotki",
    },
    Unit {
        symbol: "€",
        feminine: false,
        singular: "evro",
        dual: "evra",
        plural: "evri",
        accusative_plural: "evre",
        genitive_plural: "evrov",
        genitive_singular: "evra",
        accusative_singular: "evro",
        dative_singular: "evru",
        instrumental_singular: "evrom",
        dual_dative: "evroma",
        plural_dative: "evrom",
        plural_locative: "evrih",
        plural_instrumental: "evri",
    },
    Unit {
        symbol: "$",
        feminine: false,
        singular: "dolar",
        dual: "dolarja",
        plural: "dolarji",
        accusative_plural: "dolarje",
        genitive_plural: "dolarjev",
        genitive_singular: "dolarja",
        accusative_singular: "dolar",
        dative_singular: "dolarju",
        instrumental_singular: "dolarjem",
        dual_dative: "dolarjema",
        plural_dative: "dolarjem",
        plural_locative: "dolarjih",
        plural_instrumental: "dolarji",
    },
    Unit {
        symbol: "°",
        feminine: true,
        singular: "stopinja",
        dual: "stopinji",
        plural: "stopinje",
        accusative_plural: "stopinje",
        genitive_plural: "stopinj",
        genitive_singular: "stopinje",
        accusative_singular: "stopinjo",
        dative_singular: "stopinji",
        instrumental_singular: "stopinjo",
        dual_dative: "stopinjama",
        plural_dative: "stopinjam",
        plural_locative: "stopinjah",
        plural_instrumental: "stopinjami",
    },
];

/// A unit's sign at or after `pos` (spaces allowed): %, €, $, °, °C, °F, not
/// glued to a letter.
pub(crate) fn unit_at(t: Text, pos: usize) -> Option<UnitAt> {
    t.unit_at(pos, &UNITS, " Celzija")
}

fn is_month_genitive(word: &str) -> bool {
    MONTHS_GENITIVE.contains(&word)
}

/// Whether a word is a month in any case: 5. januar 2026, s 1. januarjem.
fn is_month(word: &str) -> bool {
    #[rustfmt::skip]
    const NOMINATIVES: [&str; 12] = [
        "januar", "februar", "marec", "april", "maj", "junij", "julij", "avgust", "september", "oktober", "november",
        "december",
    ];
    let stem = |month: &str| {
        month
            .strip_suffix('a')
            .is_some_and(|stem| word.strip_prefix(stem).is_some_and(|end| ["u", "em", "om"].contains(&end)))
    };
    is_month_genitive(word) || NOMINATIVES.contains(&word) || MONTHS_GENITIVE.iter().any(|month| stem(month))
}

/// The months as programs shorten them (CLDR): 5. jan. 2026.
const SHORT_MONTHS: &[&str] =
    &["jan", "feb", "mar", "apr", "maj", "jun", "jul", "avg", "sep", "sept", "okt", "nov", "dec"];

fn is_feminine_i(next: &str) -> bool {
    FEMININE_I.contains(&next)
        || (next.ends_with("ost") && next.len() > 5)
        || (next.ends_with("osti") && next.len() > 6)
        || next.ends_with("tev")
}

/// A cardinal of five and above as its last word: pet ... deset, the teens,
/// the tens and the compounds (enaindvajset); not sto, tisoč, milijon.
fn is_five_plus(word: &str) -> bool {
    ["pet", "šest", "sedem", "osem", "devet", "deset"].contains(&word)
        || ["najst", "deset", "dvajset"].iter().any(|tail| word.ends_with(tail))
}

/// The stem the oblique endings of five and above are added to: petih,
/// sedmih, osmih.
fn oblique_stem(word: &str) -> &str {
    match word {
        "sedem" => "sedm",
        "osem" => "osm",
        _ => word,
    }
}

/// The digit a number's last word is, when it is a word of its own: 1 to 4.
fn small_digit(word: &str) -> usize {
    ["ena", "dva", "tri", "štiri"].iter().position(|&digit| digit == word).map_or(0, |at| at + 1)
}

/// The word, when it starts with a lowercase letter.
fn lowercase_word<'a>(next: &Next<'a>) -> &'a str {
    if next.lowercase { next.word } else { "" }
}

/// The stem of a Slovenian ordinal from the last word of the cardinal (SP
/// 2001: pŕvi, drúgi, trétji -a -e, četŕti, pêti, šêsti, sêdmi, ôsmi, devêti,
/// desêti, enájsti, dvájseti, ênaindvájseti, stôti, dvéstoti, tisóči -a -e,
/// milijónti). Only the last word of a longer number changes: sto prvi,
/// tisoč devetsto enaindevetdeseti, dva tisoči.
fn ordinal_stem(token: &str) -> String {
    match token {
        "ena" => "prv".to_owned(),
        "dva" => "drug".to_owned(),
        "tri" => "tretj".to_owned(),
        "štiri" => "četrt".to_owned(),
        "sedem" => "sedm".to_owned(),
        "osem" => "osm".to_owned(),
        _ if token.ends_with("sto") => format!("{token}t"),
        _ if token.starts_with("milijon") => "milijont".to_owned(),
        _ if token.starts_with("milijard") => "milijardt".to_owned(),
        // pet, šest, devet, deset, the teens, the tens, the compounds, tisoč
        _ => token.to_owned(),
    }
}

/// A Slovenian ordinal with the adjectival ending the sentence asks for:
/// "ega" of a date (sedmega oktobra, enaintridesetega), "o" of prvo mesto,
/// "em" of na prvem mestu, "ih" of v devetdesetih letih. The soft stems
/// (tretj-, tisoč-) take -e for the -o of the neuter (tretje mesto, SP 2001
/// trétji -a -e; tisóči -a -e) and keep it for the feminine accusative and
/// instrumental, written "O" (tretjo nagrado, s tretjo nagrado).
pub(crate) fn ordinal(r: &NumberReader, number: &str, ending: &str) -> String {
    if number.is_empty() {
        return String::new();
    }
    let mut words = r.number_to_words(strip_zeros(number));
    let token = last_token(&words);
    let stem = ordinal_stem(&words[token..]);
    let ending = match ending {
        // The feminine accusative and instrumental, which the soft stems keep (tretjo nagrado)
        "O" => "o",
        "o" if ["j", "c", "č", "š", "ž"].iter().any(|soft| stem.ends_with(soft)) => "e",
        "Om" => "om",
        _ => ending,
    };
    say(&mut words, token, &(stem + ending));
    words
}

/// A Slovenian decimal: the whole part, "cela" agreeing with it (ena cela,
/// dve celi, tri cele, štiri cele, pet celih, nič celih, enaindvajset celih:
/// SSKJ "ena cela, pet stotink"; the compounds like every number from five
/// up), then the digits after the comma as one number, leading zeros each
/// as nič (nič celih nič ena: SSKJ).
pub(crate) fn decimal(r: &NumberReader, whole: &str, fraction: &str) -> String {
    let mut words = r.number_to_words(whole);
    let clean = strip_zeros(whole);
    feminine_two(&mut words); // dve celi
    words += match last_digit(clean) {
        _ if !ones_alone(clean) => " celih",
        b'1' => " cela",
        b'2' => " celi",
        b'3' | b'4' => " cele",
        _ => " celih",
    };
    words.push(' ');
    let mut decimals = r.digit_group_to_words(fraction);
    feminine_two(&mut decimals); // tri cele dve: dve desetinki
    words + &decimals
}

/// A Slovenian number that ends in a 2 of its own (dva, sto dva, dva tisoč
/// dva; not dvaindvajset, dvanajst) in the feminine.
pub(crate) fn feminine_two(words: &mut String) {
    if words == "dva" || words.ends_with(" dva") {
        words.pop();
        words.push('e');
    }
}

/// Whether the noun phrase in -o after an ordinal or a numeral is neuter
/// (tretje mesto) or the feminine accusative or instrumental (tretjo
/// nagrado, s tretjo nagrado; a listener's report of 2026-11-03): the
/// generated table of the neuter nouns in -o (`nouns`), the feminine being
/// the commoner and the default. When the word after it is in -o too the
/// first may be an adjective, and the second decides (tretjo zlato medaljo,
/// tretje veliko mesto). Only tretji shows the difference; prvo, drugo, peto
/// are the same in both genders.
fn is_neuter_o(next: &str, after_next: &str) -> bool {
    if after_next.len() >= 3 && after_next.ends_with('o') && !after_next.as_bytes()[0].is_ascii_digit() {
        return is_neuter_noun_o(after_next);
    }
    // An adjective and a neuter noun in -je or -šče (tretje politično
    // zatočišče, tretje veliko nadstropje); not a verb (prejme, deluje) nor
    // a feminine genitive in -ije (tretjo nagrado akcije)
    if after_next.len() >= 5
        && ((after_next.ends_with("je") && !after_next.ends_with("uje") && !after_next.ends_with("ije"))
            || after_next.ends_with("šče"))
    {
        return true;
    }
    is_neuter_noun_o(next)
}

/// The ordinal's ending before a regular feminine a-stem: lexical identity
/// avoids treating e.g. ure as neuter (the broad -re guess). Singular oblique
/// forms and plural forms are shared by many everyday/UI nouns. Source: SP
/// 2001 paradigms (Fran).
fn feminine_ordinal_ending(word: &str, genitive: bool) -> &'static str {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "ur", "minut", "sekund", "knjig", "sob", "oseb", "nagrad", "držav", "hiš", "žen",
        "šol", "stavb", "ulic", "slik", "datotek", "map", "aplikacij", "različic", "točk",
        "skupin", "lig", "sezon", "vrst", "občin", "naprav", "nalog", "besed", "strank",
        "faz", "zmag", "tekm", "etap", "ekip", "vlog", "dam", "pošt", // (ISSUES.md I-278)
    ];
    for n in 1..=3.min(word.len().saturating_sub(1)) {
        let Some((stem, end)) = word.split_at_checked(word.len() - n) else { continue };
        if !STEMS.contains(&stem) {
            continue;
        }
        match end {
            "a" => return if genitive { "ih" } else { "a" },
            "e" => return "e",
            "i" => return if genitive { "ih" } else { "i" },
            "o" => return "O",
            "ah" => return "ih",
            "am" => return "im",
            "ami" => return "imi",
            "ama" => return "ima",
            _ => {}
        }
    }
    ""
}

/// The ending of an ordinal before the word `next`, after the word `prev`
/// (both in small letters; `after_next` the lowercase word after `next`, or
/// empty): the adjectival endings as the noun's case, gender and number show
/// them. "" keeps the cardinal (nothing counted: 2. je, 2. deluje).
fn ordinal_ending(prev: &str, next: &str, after_next: &str) -> &'static str {
    // After a word that is not a preposition, a copula, a conjunction or a
    // particle the phrase in -a is a genitive attribute (odstavka 3. člena,
    // začetek 2. tisočletja, pari 3. kola); at the head of the clause or after
    // je, so, in, pa ... the feminine nominative (1. nagrada, 2. liga, 80.
    // leta, 100. obletnica)
    #[rustfmt::skip]
    const BEFORE_SUBJECT: &[&str] = &[
        "je", "so", "bo", "bodo", "bil", "bila", "bilo", "bili", "ni", "in", "ali", "pa", "ter", "tudi", "še", "kot",
        "to", "ta", "le", "samo", "kar", "sicer", "torej", "npr", "oziroma", "zdaj", "danes", "že", "šele",
    ];
    if is_month_genitive(next) {
        return "ega"; // sedmega oktobra
    }
    // (• 1. glava: a sign is no word that governs)
    let after_subject = prev.chars().all(|c| !c.is_alphanumeric()) || BEFORE_SUBJECT.contains(&prev);
    // (med 15. stoletjem in 18. stoletjem)
    if next == "stoletjem" {
        return "im";
    }
    // A century: v osemnajstem st., konec devetnajstega st.; the abbreviation itself is
    // read as it is written (ISSUES.md I-211)
    if next == "st" {
        return match prev {
            _ if after_subject => "o",
            "z" | "s" => "ega",
            _ if WITH_LOCATIVE.contains(&prev) => "em",
            _ if WITH_INSTRUMENTAL.contains(&prev) => "im",
            _ if WITH_DATIVE.contains(&prev) => "emu",
            _ => "ega",
        };
    }
    // (prva hči, prvo hčer, prvi oče, prvi polfinale; ISSUES.md I-248, I-249)
    if FEMININE_NOMINATIVE.contains(&next) {
        return "a";
    }
    if ["hčer", "mater"].contains(&next) && !WITH_GENITIVE.contains(&prev) {
        return "O";
    }
    if is_masculine_e(next) {
        return "i";
    }
    // za prve tri mesece, prvih pet let; at the head it is a step (1. dve jajci stepemo)
    match next {
        "tri" | "štiri" if !prev.is_empty() => return "e",
        "pet" | "šest" | "sedem" | "osem" | "devet" | "deset" | "sto" if !prev.is_empty() => return "ih",
        _ => {}
    }
    if next.len() < 3 || NOT_COUNTED.contains(&next) || next.ends_with("uje") || next.ends_with("jte") {
        return "";
    }
    // Do 15. pošljite vlogo, Od 5. veljajo nova pravila: the day of a month
    if ["do", "od"].contains(&prev) && (is_command(next) || readings::is_finite_verb(&next.chars().collect::<Vec<_>>()))
    {
        return "ega";
    }
    let governed = [WITH_GENITIVE, WITH_LOCATIVE, WITH_INSTRUMENTAL, WITH_DATIVE].iter().any(|w| w.contains(&prev));
    if !governed && is_command(next) {
        return ""; // 1. odprite program
    }
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));
    let genitive = WITH_GENITIVE.contains(&prev) || prev == "z" || prev == "s";
    let dative = WITH_DATIVE.contains(&prev);
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    let feminine = feminine_ordinal_ending(next, genitive);
    if !feminine.is_empty() {
        return feminine;
    }
    // The nominatives that end like another case: 1. naslov, 1. uspeh, 1. dom. Until
    // 2026-12-29 these were prvih naslov and prvim dom (ISSUES.md I-278). With the rules
    // below 608 of the 680 ordinals that SUK 1.1 has in words are read as they are written
    // there, 563 before
    #[rustfmt::skip]
    const NOMINATIVES: &[&str] = &[
        "naslov", "podnaslov", "lov", "ribolov", "ulov", "pokrov", "krov", "rov", "ostrov", "blagoslov", "šov",
        "odsev", "odmev", "lev", "hlev", "spev", "gnev", "uspeh", "neuspeh", "smeh", "nasmeh", "posmeh", "greh",
        "oreh", "strah", "prah", "mah", "zamah", "razmah", "predah", "almanah", "pridih", "oddih", "dih", "navdih",
        "vzdih", "menih", "tepih", "prepih", "dom", "dvom", "zlom", "simptom", "prelom", "atom", "slalom", "veleslalom",
        "sindrom", "kromosom", "kamnolom", "aerodrom", "režim", "dim", "sinonim", "kostim", "psevdonim", "tim",
        "nov",
    ];
    if NOMINATIVES.contains(&next) || is_nominative_em(next) {
        return "i";
    }
    // za prvo odločitev, na tretjo stran, izberite drugo možnost; vaje prve pomoči
    if is_feminine_i(next) {
        let accusative = ["v", "na", "ob", "po", "za", "čez", "skozi", "pred", "nad", "pod", "med"].contains(&prev)
            || prev.len() > 3 && ["ti", "ite", "jte", "jo", "šo", "vo"].iter().any(|tail| prev.ends_with(tail));
        return match last_digit(next) {
            b'i' if WITH_LOCATIVE.contains(&prev) || dative => "i",
            b'i' => "e",
            _ if genitive => "ih",
            _ if accusative => "O",
            _ => "a",
        };
    }
    // The endings that show the case by themselves: s prvimi koraki, v
    // devetdesetih letih
    const BY_ENDING: [(&[&str], &str); 5] = [
        (&["ega"], "ega"),
        (&["emu"], "emu"),
        (&["ima", "ema", "oma"], "ima"),
        (&["imi", "ami"], "imi"),
        (&["ih", "ah", "eh", "ov", "ev"], "ih"),
    ];
    if let Some(&(_, ending)) = BY_ENDING.iter().find(|(tails, _)| ends(tails)) {
        return ending;
    }
    // pred prvim letom, z nekdanjim prvim možem, petkovim prvim državnim srečanjem; ob
    // devetdesetem rojstnem dnevu, v prvem letošnjem četrtletju
    if ends(&["om", "im"]) || (ends(&["em"]) && (instrumental || prev.ends_with("im"))) {
        return "im";
    }
    if ends(&["em"]) && (WITH_LOCATIVE.contains(&prev) || prev.ends_with("em")) {
        return "em";
    }
    if ["let", "ur", "dni"].contains(&next) {
        return "ih"; // konec 80. let
    }
    match last_digit(next) {
        // do tretjega razreda
        b'a' if genitive => "ega",
        // A masculine noun's genitive or animate accusative, or its
        // nominative in -a (the generated table): videl sem tretjega otroka,
        // prvi kolega (leta is the decades' nominative plural too, 80. leta;
        // a year's "1958. leta" is made the genitive by ordinal_before())
        b'a' => match if next == "leta" { None } else { noun_a_kind(next) } {
            Some(NounA::Genitive) if ["so", "bodo", "niso"].contains(&prev) => "a", // so prva pogajanja
            Some(NounA::Genitive) => "ega",
            Some(NounA::Masculine) => "i",
            // prva stran; izšla je prva številka, končuje se prva faza; odstavka tretjega člena
            // (5. razdelka zakona, 2. bataljon 506. polka)
            None if after_subject || ends(FEMININE_TAILS) && !GENITIVES_IN_A.contains(&next) => "a",
            None => "ega",
        },
        // tretje nadstropje; prve knjige
        b'e' if MASCULINE_PLURAL.contains(&next) => "i",
        b'e' if ["dete", "ime", "dekle"].contains(&next) || ends(&["šče"]) || is_neuter_je(next) => "o",
        b'e' => "e",
        b'o' if is_neuter_o(next, after_next) => "o", // prvo mesto, tretje mesto
        b'o' => "O",                                  // tretjo nagrado
        b'u' if dative => "emu",                      // k prvemu členu
        b'u' => "em",                                 // na prvem mestu
        _ => "i",                                     // ob peti uri, prvi koraki; tretji člen, sedmi oktober
    }
}

/// The endings of the nouns and adjectives in -a that are feminine where the table of the
/// genitives does not have the word: of 100 such words in SUK 1.1 98 are (ISSUES.md I-278).
#[rustfmt::skip]
const FEMININE_TAILS: &[&str] = &[
    "na", "ca", "ba", "ša", "ska", "ška", "nka", "lka", "ada", "ova", "eva", "iva", "iza", "ura", "eča", "oča",
    "ira", "cija", "sija", "zija", "gija", "fija", "nija", "dnja", "šnja", "pnja", "šja", "žja", "daja", "deja",
    "žava", "kava", "tava", "lava", "lika", "sama", "jiga", "veza", "aloga", "cesta", "hvala",
];
/// The genitives that end as those do and that the table does not have.
#[rustfmt::skip]
const GENITIVES_IN_A: &[&str] = &[
    "razdelka", "klica", "polka", "pešpolka", "eskadrona", "skvadrona", "kanona", "grafikona", "kanjona", "bilijona",
    "aviona", "zapiska", "kamna", "clena", "nisana", "ramadana",
];
/// The plurals in -je: prvi ljudje, prvi gostje.
#[rustfmt::skip]
const MASCULINE_PLURAL: &[&str] = &[
    "ljudje", "fantje", "gostje", "kmetje", "študentje", "možje", "lasje", "sosedje", "gospodje", "očetje", "bratje",
    "zobje",
];

/// Whether a word in -je is a neuter noun: prvo življenje, prvo področje; not prve stopnje, prve
/// ladje, prve pogoje, prve aranžmaje (the nouns are those of SUK 1.1; ISSUES.md I-278).
fn is_neuter_je(word: &str) -> bool {
    #[rustfmt::skip]
    const FEMININE: &[&str] = &[
        "izkušnje", "stopnje", "gradnje", "izgradnje", "volje", "želje", "zemlje", "motnje", "vožnje", "nedelje",
        "ladje", "grožnje", "sanje", "kuhinje", "krivulje", "kampanje", "kaplje", "češnje", "višnje", "sadnje",
        "vadnje",
    ];
    // (temelje, cilje, partnerje, vlagatelje: the accusative of the masculine plural)
    const PLURAL: [&str; 8] = ["temelje", "cilje", "konje", "telje", "arje", "tnerje", "torje", "pirje"];
    word.strip_suffix("je").is_some_and(|stem| !stem.ends_with(['a', 'e', 'i', 'o', 'u']))
        && !FEMININE.contains(&word)
        && !["izvodnje", "inje"].iter().any(|tail| word.ends_with(tail))
        && !PLURAL.iter().any(|tail| word.ends_with(tail))
}

/// Whether a word is a command: odprite, dodajte, klikni. The number before it
/// is that of a step (1. odprite program) and counts nothing (ISSUES.md I-146).
/// The table of the finite verbs has no spelling that a noun has as often
/// (zaščite, kredite).
pub(crate) fn is_command(word: &str) -> bool {
    (word.ends_with("ite") || word.ends_with("jte")) && readings::is_finite_verb(&word.chars().collect::<Vec<_>>())
        || COMMANDS.contains(&word)
}

/// Whether a word is a label in a form that can have several numbers with a point behind
/// it: točke, točkah, točkama, iz točk, v členih, iz členov, različici.
fn is_plural_label(word: &str) -> bool {
    const ENDINGS: [&str; 13] = ["", "a", "e", "i", "ah", "ih", "ama", "ema", "oma", "am", "ami", "ov", "om"];
    const VERSIONS: [&str; 3] = ["različic", "verzij", "inačic"];
    // (the singular has these too: člen, odstavek, členom)
    let singular = ["člen", "odstavek", "odstavk", "razdelek", "odsek", "del", "dela", "primer", "členom"];
    !singular.contains(&word)
        && [DECIMAL_LABELS, &VERSIONS]
            .iter()
            .flat_map(|stems| stems.iter())
            .any(|stem| word.strip_prefix(stem).is_some_and(|ending| ENDINGS.contains(&ending)))
}

/// Whether the number at `start` belongs to a word before it that has a number
/// with a decimal point, so that 3.4. is no day and month. Its last period ends
/// before `stop`.
fn is_labelled(t: Text, start: usize, stop: usize) -> bool {
    const ENDINGS: [&str; 13] = ["", "a", "e", "i", "o", "u", "om", "em", "jo", "ju", "ja", "je", "ah"];
    const COPULAS: &[&str] =
        &["je", "znaša", "znašala", "znašal", "bila", "bil", "bilo", "mu", "ji", "jim", "približno"];
    let one_of = |word: &str, stems: &[&str]| {
        stems.iter().any(|stem| word.strip_prefix(stem).is_some_and(|ending| ENDINGS.contains(&ending)))
    };
    let mut prev = t.prev_word(start);
    if let Some(first) = t.before_joined_decimal(&prev)
        && is_plural_label(&first.word)
    {
        return true; // v točkah 3.1. in 3.2. te priloge
    }
    let many = ["ih", "ama", "ema", "ov"].iter().any(|tail| prev.word.ends_with(tail)) && is_plural_label(&prev.word);
    if many || prev.word != "dela" && prev.word != "delo" && one_of(&prev.word, DECIMAL_LABELS) {
        return true;
    }
    // With a word between, a decimal has its last period only at the end of a
    // sentence, and a date also before a small letter: Različica je 5.3.
    // objavljena (ISSUES.md I-162)
    let next = t.next_word(stop);
    // (5.3.–10.3., but Ocena je 4.8. – najvišja)
    let dash = t.behind_dash(next.begin).filter(|&end| next.begin == stop || t.is_digit(t.skip_spaces(end)));
    let ends = !next.lowercase && t.at(next.begin) != b'/' && dash.is_none();
    // Različica je 3.2. in je na voljo, but Različica je 5.3. objavljena
    let goes_on = ["in", "a", "ali", "pa", "ter"].contains(&next.word) && !t.date_at(t.skip_spaces(next.end));
    let (mut between, mut value) = (false, false);
    for _ in 0..4 {
        if !COPULAS.contains(&prev.word.as_str()) {
            // (Temperatura 24.12. je bila rekordna)
            let apart = between || prev.word.starts_with("temperatur");
            let numbered =
                one_of(&prev.word, &["magnitud", "koeficient"]) || goes_on && !prev.word.starts_with("temperatur");
            return one_of(&prev.word, MEASURES) && (ends || !apart || value || numbered);
        }
        between = true;
        // (no day: Ocena znaša 4.8. in raste)
        value |= prev.word.starts_with("znaša") || prev.word == "približno";
        prev = t.prev_word(prev.begin);
    }
    false
}

/// The word an ordinal counts whose period ends before `pos`: the next one, or
/// the one behind the letter of a class (3. b razreda) or behind sv. (po 2. sv. vojni).
fn counted_word(t: Text, pos: usize) -> Next {
    t.noun_at(t.class_letter(pos).unwrap_or(pos))
}

/// The ending of an ordinal whose noun stands behind a later one: konec 19. in
/// začetek 20. stoletja (ISSUES.md I-151). Only with nouns of time and classes,
/// and only where the word before the ordinal shows its case; else "".
fn shared_ending(prev: &str, noun: &str) -> &'static str {
    #[rustfmt::skip]
    const PHASES: &[&str] = &[
        "konec", "konca", "koncu", "koncem", "začetek", "začetka", "začetku", "začetkom", "sredi", "sredina", "sredine",
        "sredini", "sredino", "polovica", "polovice", "polovici", "polovico", "del", "dela", "delu", "iztek", "izteku",
        "ponedeljek", "ponedeljka", "torek", "torka", "sreda", "srede", "sredo", "četrtek", "četrtka", "petek", "petka",
        "sobota", "sobote", "soboto", "nedelja", "nedelje", "nedeljo",
    ];
    const TIMES: [&str; 8] = ["stoletj", "tisočletj", "desetletj", "razred", "mesec", "teden", "tedn", "letnik"];
    let month = is_month_genitive(noun);
    if !(month || TIMES.iter().any(|stem| noun.starts_with(stem))) {
        ""
    } else if PHASES.contains(&prev) || WITH_GENITIVE.contains(&prev) {
        "ega"
    } else if month {
        ""
    } else if ["v", "na", "o", "po", "pri"].contains(&prev) {
        "em"
    } else if ["med", "pred"].contains(&prev) {
        "im"
    } else {
        ""
    }
}

/// Ordinals that commas and slashes join, in words, and the end of what they
/// take: prvi, drugi in tretji razred, štiriindvajsetega (a short pause)
/// petindvajsetega decembra. Years are cardinals in Slovenian: šolsko leto dva
/// tisoč triindvajset (a short pause) dva tisoč štiriindvajset.
fn chain_words(r: &NumberReader, t: Text, i: usize, chain: &OrdinalChain) -> Option<(String, usize)> {
    let after = chain.end + usize::from(chain.dotted);
    let next = t.next_word(after);
    let goes_on = next.lowercase || t.class_letter(after).is_some();
    let words = if chain.years {
        if !chain.links.contains(&ChainLink::Slash) {
            return None;
        }
        chain.words(true, |number| r.number_to_words(number))
    } else {
        // The last one is the day of a date: 24./25. 12. 2026
        let days = || chain.words(false, |number| ordinal(r, number, "ega"));
        if let Some((end, groups)) = t.parse_date(chain.last) {
            return Some((days() + &r.date_to_words(&groups), end));
        }
        if let Some((words, end)) = short_date(r, t, chain.last, "ega") {
            return Some((days() + &words, end));
        }
        if !goes_on {
            return None;
        }
        let noun = counted_word(t, after);
        let following = t.next_word(noun.end);
        let ending = ordinal_ending(&t.prev_word(i).word, noun.word, lowercase_word(&following));
        if ending.is_empty() || chain.numbers[0] == "0" {
            return None;
        }
        chain.words(true, |number| ordinal(r, number, ending))
    };
    let glued = goes_on && next.begin == after;
    Some((if glued { words + " " } else { words }, if goes_on { after } else { chain.end }))
}

/// A number with a fraction, with the comma or the point it is written with.
fn fractional(r: &NumberReader, whole: &str, comma: bool, fraction: &str) -> String {
    if comma {
        return decimal(r, whole, fraction);
    }
    let mut words = r.number_to_words(whole);
    feminine_two(&mut words); // dve pika pet
    words + r.separator_words(b'.') + &r.digit_group_to_words(fraction)
}

/// A number with its unit's sign: deset odstotkov, ena cela pet stopinje Celzija.
fn with_unit(r: &NumberReader, number: &Decimal, (unit, _, scale): UnitAt, case: Case) -> String {
    match number.fraction {
        None => count(r, number.whole, unit, scale, case, false),
        Some(fraction) => {
            format!("{} {}{scale}", fractional(r, number.whole, number.comma, fraction), unit.genitive_singular)
        }
    }
}

/// A range with a decimal in it: nič celih pet do en mililiter, dva do dve celi
/// pet odstotka (ISSUES.md I-145). A whole number agrees with the noun, which a
/// decimal has in the genitive singular: eno do ena cela pet leta. The words
/// and the end of what they take; a number that counts nothing is the loop's.
fn decimal_range(r: &NumberReader, t: Text, i: usize, range: &DecimalRange, prev: &Prev) -> (String, usize) {
    let end = range.right.end;
    let next = t.next_word(end);
    let noun = if next.begin > end { lowercase_word(&next) } else { "" };
    // (2-2,5 kubičnih metrov)
    let behind = t.next_word(next.end);
    let counted = if noun.ends_with("ih") && behind.lowercase { behind.word } else { noun };
    let unit = unit_at(t, end);
    let case = unit_case(t, prev);
    let left = match (range.left.fraction, unit) {
        (Some(fraction), _) => fractional(r, range.left.whole, range.left.comma, fraction),
        (None, Some((unit, _, scale))) => count(r, range.left.whole, unit, scale, case, true),
        (None, None) => {
            let mut words = r.number_to_words(range.left.whole);
            let abbreviation = next.word.to_ascii_lowercase();
            // The genitive singular of the decimal, or the genitive plural as
            // behind a whole number: 2-2,5 kilogramov, 1-1,5 let (ISSUES.md I-165)
            let neuter_o = |stem: &str| is_neuter_noun_o(&format!("{stem}o"));
            let neuter = counted.strip_suffix('a').is_some_and(neuter_o)
                || !counted.is_empty() && neuter_o(counted)
                || counted.ends_with("letja")
                || counted.ends_with("letij")
                || ["jajca", "jajc"].contains(&counted);
            // (meritev, breskev: feminine)
            let feminine = counted.ends_with("tev") || counted.ends_with("kev");
            let masculine = !neuter && !feminine && ["a", "ov", "ev"].iter().any(|tail| counted.ends_with(tail))
                || ["dni", "dne"].contains(&counted)
                || MASCULINE_UNITS.contains(&abbreviation.as_str());
            /// 1-1,5 kozarec vode: masculine nouns as behind a one
            #[rustfmt::skip]
            const SINGULARS: &[&str] = &[
                "dan", "mesec", "teden", "kozarec", "liter", "deciliter", "mililiter", "meter", "kilometer",
                "centimeter", "milimeter", "kilogram", "gram", "miligram", "hektar", "lonček", "odstotek", "evro", "bar",
                "paket", "zavitek", "krog", "strok", "šopek", "ščepec", "vršiček", "obrok", "korak", "semester",
            ];
            match range.left.whole {
                "1" if masculine => words = "en".to_owned(),
                "1" if SINGULARS.contains(&counted) => words = "en".to_owned(),
                // (1-1,5 uro: the accusative)
                "1" if neuter || counted.ends_with('o') => words = "eno".to_owned(),
                "2" if !masculine => words = "dve".to_owned(),
                _ => {}
            }
            words
        }
    } + &Link::Dash.join();
    match (range.right.fraction, unit) {
        (Some(fraction), Some((unit, unit_end, scale))) => {
            let right = fractional(r, range.right.whole, range.right.comma, fraction);
            (format!("{left}{right} {}{scale}", unit.genitive_singular), unit_end)
        }
        (None, Some((unit, unit_end, scale))) => {
            (left + &count(r, range.right.whole, unit, scale, case, false), unit_end)
        }
        (None, None) if !noun.is_empty() => {
            let mut right = r.number_to_words(range.right.whole);
            // nič celih pet do ene žlice: the noun is the decimal's too, in the
            // genitive singular
            if range.right.whole == "1" && noun.ends_with('e') && !noun.ends_with("je") && !noun.ends_with("šče") {
                right = "ene".to_owned();
            } else {
                agree(t, i, end, &mut right);
            }
            (left + &right, end)
        }
        // (slike 5.10–5.12. prikazujejo: the second is no date either)
        (Some(fraction), None) if t.date_at(range.right_begin) => {
            let silent = usize::from(t.at(end) == b'.' && t.next_word(end + 1).lowercase);
            (left + &fractional(r, range.right.whole, range.right.comma, fraction), end + silent)
        }
        _ => (left, range.right_begin),
    }
}

/// The stem of a multiplicative (enkrat, dvakrat, trikrat, štirikrat,
/// petkrat, stokrat: SP 2001 ênkrat, dvákrat) and of a compound with a
/// number (enosobno, dvoletni, triletna, štiriletni, petdnevni,
/// desetletnica, dvajsetletnik, stoletnica: SP dvóléten, desétlétnica),
/// from the digits; a longer number is written as one word (stopetdeset-).
fn number_stem(digits: &str, words: &str, multiplicative: bool) -> String {
    match digits {
        "1" => if multiplicative { "en" } else { "eno" }.to_owned(),
        "2" => if multiplicative { "dva" } else { "dvo" }.to_owned(),
        _ => words.replace(' ', ""),
    }
}

/// The adjective that a percent sign and its ending make behind a number that ends at `end`,
/// and its end: 70%-ni, 5 %-na odstotni, odstotna (ISSUES.md I-252).
fn percent_adjective(t: Text, end: usize) -> Option<(String, usize)> {
    const ENDINGS: [&str; 11] = ["i", "a", "o", "e", "ega", "emu", "em", "im", "ih", "imi", "ima"];
    let sign = end + usize::from(t.at(end) == b' ');
    if !t.has(sign, "%-") || !t.lowercase_at(sign + 2) {
        return None;
    }
    let word = t.next_word(sign + 2);
    if ["en", "ten"].contains(&word.word) {
        return Some(("odstoten".to_owned(), word.end));
    }
    let ending = word.word.strip_prefix('t').unwrap_or(word.word).strip_prefix('n')?;
    ENDINGS.contains(&ending).then(|| (format!("odstotn{ending}"), word.end))
}

/// The word a number makes with what it is written on to, and its end: 2x and
/// 2-krat dvakrat, 2-letni dvoletni. `end` is the number's end, `words` are its
/// words. Without the hyphen only what is no word of its own: 27letni, 2krat (ISSUES.md
/// I-251).
fn compounded(t: Text, digits: &str, words: &str, end: usize) -> Option<(String, usize)> {
    const GLUED: [&str; 8] = ["letn", "dnevn", "mesečn", "tedensk", "minutn", "krat", "odstotn", "sobn"];
    if let Some((word, stop)) = percent_adjective(t, end) {
        return Some((number_stem(digits, words, false) + &word, stop));
    }
    if t.lowercase_at(end) {
        let word = t.next_word(end);
        // (a name of the net: 7dnevno.si)
        let of_net = t.at(word.end) == b'.' && t.is_letter(word.end + 1);
        return (!of_net && GLUED.iter().any(|part| word.word.starts_with(part)))
            .then(|| (number_stem(digits, words, word.word.starts_with("krat")) + word.word, word.end))
            .or_else(|| t.times_end(end).map(|stop| (number_stem(digits, words, true) + "krat", stop)));
    }
    if t.at(end) == b'-' && t.lowercase_at(end + 1) {
        let mut stop = end + 1;
        while stop < t.len() && t.is_word(stop) && !t.is_digit(stop) {
            stop += 1;
        }
        let word = t.str(end + 1, stop);
        let times = word.starts_with("krat");
        return (times || (word.len() >= 4 && !t.is_digit(stop)))
            .then(|| (number_stem(digits, words, times) + word, stop));
    }
    t.times_end(end).map(|stop| (number_stem(digits, words, true) + "krat", stop))
}

/// A number with an ending of its ordinal written on to it by a hyphen, and the end of
/// that: 90-ih devetdesetih, 5-ega petega, 7-mi sedmi (ISSUES.md I-187). The same written
/// on without the hyphen, 90ih, 5ti, but for a letter alone (I-251).
fn with_ending(r: &NumberReader, t: Text, digits: &str, end: usize) -> Option<(String, usize)> {
    const ENDINGS: [&str; 12] = ["ih", "im", "imi", "ima", "ega", "emu", "em", "a", "e", "i", "o", "om"];
    let hyphen = t.at(end) == b'-';
    let begin = end + usize::from(hyphen);
    if !t.lowercase_at(begin) {
        return None;
    }
    let mut stop = begin;
    while stop < t.len() && t.is_word(stop) && !t.is_digit(stop) {
        stop += 1;
    }
    if t.is_digit(stop) || t.at(stop) == b'-' && t.is_digit(stop + 1) {
        return None;
    }
    let word = t.str(begin, stop);
    // (2em of a style sheet)
    if !hyphen && (word.chars().count() == 1 || word == "em") {
        return None;
    }
    let mut cardinal = r.number_to_words(strip_zeros(digits));
    let token = last_token(&cardinal);
    // The cases of the cardinal: ob 4-ih štirih, v 3-eh treh, z 2-ema dvema
    let counted = match (&cardinal[token..], word) {
        ("dva", "eh") => "dveh",
        ("dva", "ema") => "dvema",
        ("tri", "eh") => "treh",
        ("tri", "em") => "trem",
        ("tri", "emi") => "tremi",
        ("štiri", "ih" | "rih") => "štirih",
        ("štiri", "im" | "rim") => "štirim",
        ("štiri", "imi" | "rimi") => "štirimi",
        ("sedem", "mi") if t.next_word(stop).word.ends_with("ami") => "sedmimi",
        ("osem", "mi") if t.next_word(stop).word.ends_with("ami") => "osmimi",
        _ => "",
    };
    if !counted.is_empty() {
        say(&mut cardinal, token, counted);
        return Some((cardinal, stop));
    }
    let stem = ordinal_stem(&cardinal[token..]);
    // (5-ti, 7-mi, 1-vi: the last letter of the stem is written too; a vowel alone is a
    // class, 5-a)
    let doubled = word.strip_prefix(stem.chars().next_back()?).filter(|ending| ENDINGS.contains(ending));
    let ending = doubled.or_else(|| (word.len() > 1 && ENDINGS.contains(&word)).then_some(word))?;
    Some((ordinal(r, digits, ending), stop))
}

/// A Slovenian 1, 2, 3 or 4 at the end of the number in [start, end) of the
/// text agrees with what it counts (dvá dvé dvé, dvéh, dvéma; tríje trí, tréh,
/// trém, trémi; štírje štíri, štírih, štírim, štírimi; èn êna êno: SSKJ²,
/// Slovenski pravopis 2001). Asked for by a
/// Slovenian listener (2 koša, T2, en koš, trije koši, z dvema žličkama). The
/// ending of the next word and the preposition before the number decide; there
/// is no parser here, so a word that could be something else leaves the plain
/// form (ena, dve, tri, štiri), the names of the numbers:
///   - The number 2 counting nothing is dve. The same listener asked for it where
///     it stands alone; SP 2001, § 11, SSKJ² (ena in ena je dve) and the Jezikovna
///     svetovalnica ("Uporaba dva in dve", 2014) give the rest: 1, 2, 3, 0 1 2,
///     2 plus 2, 2 je sodo, pritisni 2, stran 2, točka 2, slika 2. A feminine or a
///     neuter noun before it asks for dve anyway.
///   - dva stays in what is the name of a thing: glued to letters or after a
///     hyphen or a slash (T2, T-2, PS/2, A-2 liga, 2kg, 2-krat), after another
///     capitalized word (Pentium 2, Voyager 2), after a masculine noun (člen 2,
///     korak 2, monitor 2), before a capital or a sign of a unit (2 %, 2 €).
///   - -ama, -oma, -ema: the dual's instrumental and dative (z dvema žličkama).
///     -ami, -imi: the plural's (s tremi žlicami). -ah, -eh, -ih, -ov, -ev: the
///     locative and genitive (v dveh urah, v treh dneh, dveh mesecev). A word
///     with no ending after a preposition with the genitive (do treh let); -i
///     after z, s, pred, med (pred dvema leti, s tremi otroki); -am, -em after
///     k, h, proti (k trem osebam).
///   - 1 after a preposition: enega, ene (do enega leta, od ene ure), enem, eni
///     (v enem dnevu, v eni uri), enim (pred enim letom), enemu, eni.
///   - Otherwise the nominative and the accusative. 1: -a ena; -o, -e eno (not
///     evro, avto); a consonant or -i en (en koš, en glavni), but ena for the
///     feminine i-stems (ena stvar, ena možnost, ena odločitev). 2: -i, -e dve
///     (dve uri, dve veliki hiši), else dva. 3, 4: -i and the masculines in -je
///     trije, štirje (trije koši, trije ljudje), but tri, štiri for the feminine
///     i-stems (tri stvari) and dni, leti, else tri, štiri (tri koše, tri hiše).
///
/// The hour is feminine (SSKJ² "ura je dve"). On the 209 occurrences of 1 to 4
/// before a noun or an adjective in the corpus SUK 1.1 this gives the form the
/// noun's gender, number and case ask for in 185, the plain forms in 95; of the
/// 906 before anything else it changes 6.
fn agreeing_form(t: Text, start: usize, end: usize, last: &str, alone: bool) -> Option<String> {
    #[rustfmt::skip]
    const LABELS: &[&str] = &[
        "leta", "leto", "letu", "stran", "strani", "slika", "sliki", "sliko", "tabela", "tabeli", "tabelo",
        "skupina", "skupini", "skupino", "člen", "členu", "točka", "točki",
        "točko", "odstavek", "odstavku", "različica", "različici", "različico", "verzija", "verziji",
        "kanal", "kanalu", "številka", "številki", "št", "opomba", "opombi", "priloga", "prilogi",
        "faza", "fazi", "korak", "koraku", "element", "vrstica", "vrstici", "stolpec", "stolpcu",
        "zavihek", "zavihku", "gumb", "gumbu", "datoteka", "datoteki", "mapa", "mapi",
        "stopnja", "stopnji", "nivo", "del", "delu", "tier", "ulica", "ulici", "cesta", "cesti",
    ];
    // What is named by the number's name: feminine labels, and the verbs of
    // choosing a number
    #[rustfmt::skip]
    const NAMES_THE_NUMBER: &[&str] = &[
        "stran", "strani", "slika", "sliki", "sliko", "tabela", "tabeli", "tabelo", "skupina", "skupini", "skupino",
        "točka", "točki", "točko", "različica", "različici", "različico", "verzija", "verziji",
        "številka", "številki", "številko", "št", "opomba", "opombi", "priloga", "prilogi", "faza", "fazi",
        "vrstica", "vrstici", "datoteka", "datoteki", "mapa", "mapi", "stopnja", "stopnji", "ulica", "ulici",
        "cesta", "cesti", "tipka", "tipko", "možnost", "poglavje", "poglavju", "okno", "oknu", "pritisni",
        "pritisnite", "izberi", "izberite", "vnesi", "vnesite", "vtipkaj", "vtipkajte", "tapni", "tapnite", "klikni",
        "kliknite",
    ];
    const MASCULINE_O: &[&str] = &["evro", "avto", "euro", "kino", "radio", "video", "studio", "biro", "metro", "foto"];
    #[rustfmt::skip]
    const MASCULINE_FORMS: &[&str] = &[
        "dni", "dneve", "dnevi", "ljudje", "ljudi", "otroke", "otroci", "možje", "moški",
        "fantje", "bratje", "gostje", "starši", "tedne", "tedni", "mesece", "meseci",
    ];
    #[rustfmt::skip]
    const MASCULINE_JE: &[&str] = &[
        "ljudje", "gostje", "fantje", "kmetje", "možje", "študentje", "sosedje", "lasje", "vodje",
        "bratje", "gospodje", "očetje", "zobje", "škofje", "grofje", "agentje", "dedje",
    ];
    const INSTRUMENTAL: [&str; 3] = ["dvema", "tremi", "štirimi"];
    const GENITIVE: [&str; 3] = ["dveh", "treh", "štirih"];
    const DATIVE: [&str; 3] = ["dvema", "trem", "štirim"];
    const MASCULINE: [&str; 3] = ["dva", "trije", "štirje"];

    // 5 and above have their own oblique forms (petih, petimi), below
    let digit = small_digit(last);
    let five_plus = digit == 0 && is_five_plus(last);
    if digit == 0 && !five_plus {
        return None;
    }
    // Only the number 2 by itself, not sto dva or dva tisoč dva
    let name_of_number = (digit == 2 && alone).then(|| "dve".to_owned());
    // The lower number of a fraction counts nothing: 1/2 meseca as 1/2
    if t.is_denominator(start) {
        return name_of_number;
    }

    // (•1 knjiga: a sign is no letter; 3x1 tableta: the 1 counts; ISSUES.md I-204, I-208)
    let written_on = start > 0 && !t.is_digit(start - 1) && t.is_written_on(start) && !t.is_multiplied(start);
    if written_on || start > 0 && t.at(start - 1) == b'-' {
        return None;
    }

    // The word before the number, with only spaces between, in small letters
    let Prev { word: prev, capital: prev_capital, end: before, ahead, .. } = t.prev_word(start);
    let prev = prev.as_str();
    // T- 2, PS/2, PS/ 2: part of a name written with a hyphen or a slash
    if before >= 2 && matches!(t.at(before - 1), b'-' | b'/') && t.is_letter(before - 2) {
        return None;
    }
    // A capital inside a sentence is a name, and the number a part of it
    if prev_capital && !t.opens_clause(ahead) {
        return None;
    }
    // (Half-Life 2 je; but Hauterive-la-Fresse 1 hotel)
    let name_of_number = name_of_number.filter(|_| !(prev_capital && t.goes_on_with_name(ahead)));
    if digit == 2
        && prev == "je"
        && ahead >= 3
        && t.bytes(ahead - 2, ahead) == b"ra"
        && matches!(t.at(ahead - 3), b'u' | b'U')
        && (ahead == 3 || !t.is_word(ahead - 4))
    {
        return Some("dve".into()); // ura je dve
    }
    if NAMES_THE_NUMBER.contains(&prev) {
        return name_of_number;
    }
    if LABELS.contains(&prev) {
        return None;
    }
    // A masculine noun before it, by its final consonant: monitor 2, disk 2,
    // uporabnik 2, as the labels above (not plus 2, kot 2, pod 2)
    let after_masculine = prev.len() >= 3
        && !matches!(last_digit(prev), b'0'..=b'9' | b'a' | b'e' | b'i' | b'o' | b'u')
        && !NOT_COUNTED.contains(&prev);

    // The word after the number, in small letters
    let mut word = end;
    while !t.is_item_end(end) && matches!(t.at(word), b' ' | b'\t') {
        word += 1;
    }
    // An abbreviated unit written on to it is counted as one behind a blank: 2min, za
    // 1min, but not the s of a name (iPhone 2s; ISSUES.md I-209)
    let written_unit = word == end && {
        let unit = t.next_word(end).word;
        let small = unit.to_ascii_lowercase();
        let name = unit.len() == 1 && (small != unit || t.prev_word(start).word.chars().any(char::is_uppercase));
        !name && [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| units.contains(&small.as_str()))
    };
    // Nothing after it, or a mark glued to it (2. 2, 2)); a letter glued to it is
    // a compound (2-krat, 2-letni) or a name's, and a capitalized word before
    // it at the head of a clause a name like the one inside (Pentium 2)
    if word == end && !written_unit || word >= t.len() {
        let glued = word == end
            && (t.is_letter(word)
                || (t.at(word) == b'-' && t.is_letter(word + 1))
                || matches!(t.at(word), b'%' | b'$'));
        return name_of_number.filter(|_| !glued && !prev_capital && !after_masculine);
    }
    let first = t.at(word);
    let small_letter = first.is_ascii_lowercase() || ["č", "ć", "đ", "š", "ž"].iter().any(|letter| t.has(word, letter));
    let mut stop = word;
    while stop < t.len() && t.is_word(stop) {
        if t.is_digit(stop) {
            stop = word;
            break;
        }
        stop += 1;
    }
    let next = t.str(word, stop);
    // UMRLI STA 2 OSEBI, 1 OSEBA UMRLA: in a text of capitals they say nothing of a name
    // (ISSUES.md I-280)
    let capitals = |word: &str| word.chars().count() > 2 && word.chars().all(char::is_uppercase);
    let before_word = t.prev_word(start);
    let beside = [t.str(before_word.begin, before_word.end), t.next_word(stop).word];
    // (not 1 SLO ROGELJ, the code of a country)
    let whole_word = next.chars().count() > 3
        || ["DAN", "DNI", "NOČ", "URA", "URE", "URI", "URO", "LET", "KOS", "PAR"].contains(&next);
    let of_capitals = whole_word && capitals(next) && word > end && beside.into_iter().any(capitals);
    let lowered = of_capitals.then(|| next.to_lowercase());
    let next = lowered.as_deref().unwrap_or(next);
    let small_letter = small_letter || lowered.is_some();
    // KORAK 2 IZBERITE, PRILOGA 1 TABELA: the labels too
    let small_prev = prev.to_lowercase();
    let prev = if of_capitals { small_prev.as_str() } else { prev };
    if of_capitals && NAMES_THE_NUMBER.contains(&prev) {
        return name_of_number;
    }
    if of_capitals && LABELS.contains(&prev) {
        return None;
    }

    if (digit == 1 || digit == 2) && alone && next == "in" {
        let half = t.next_word(stop);
        if half.word.to_lowercase() == "pol" {
            let noun = t.next_word(half.end).word;
            let words = if digit == 2 {
                two_and_a_half(prev, noun)
            } else {
                one_and_a_half(unit_case(t, &before_word), prev, noun)
            };
            return Some(words.to_owned());
        }
    }

    // Units are not expanded, but 1 and 2 agree with the unit's noun: en kg
    // (kilogram), ena min (minuta), dve min, en MB (megabajt), en tisoč; 3
    // and 4 keep the plain form (tri kg). The capitals of MB, GB, kW count.
    let unit = next.to_ascii_lowercase();
    let feminine_unit = FEMININE_UNITS.contains(&unit.as_str());
    if !next.is_empty() && (feminine_unit || MASCULINE_UNITS.contains(&unit.as_str())) {
        if is_preposition_s(t, &t.next_word(end)) {
            return name_of_number.filter(|_| prev != "za"); // soba za dva s teraso
        }
        if !matches!(digit, 1 | 2) {
            return None;
        }
        // dva tisoč is a number, h the hour; nad 2 kg is nad dva kilograma as often as
        // nad dvema kilogramoma (SUK 1.1: 28 and 21 of all numbers)
        let case = if ["tisoč", "h"].contains(&unit.as_str()) || ["nad", "pod"].contains(&prev) {
            Case::Nominative
        } else {
            unit_case(t, &t.prev_word(start))
        };
        return Some(before_unit(case, digit == 1, feminine_unit).to_owned());
    }
    if !small_letter {
        // Another number, or a sign of arithmetic: 0 1 2 3, 2 + 2. A capital is
        // a noun of either gender (2 Slovenca), and %, $, € and ° are masculine.
        return name_of_number.filter(|_| matches!(first, b'0'..=b'9' | b'+' | b'=' | b'-' | b'*' | b'/'));
    }
    if stop == word {
        return None; // digits inside the word
    }
    // (1 e-sporočilo)
    let whole = t.whole_compound(t.next_word(word));
    let (next, stop) = if lowered.is_some() { (next, stop) } else { past_adverbs(t, whole.word, whole.end) };
    let ends = |tails: &[&str]| tails.iter().any(|tail| next.ends_with(tail));
    // je, se, ni, ki, mi: no noun; ur: od dveh ur.
    // A verb's -uje, the imperative's -jte: 2 deluje, 2 zamešajte
    if (next.len() < 3 && next != "ur") || ends(&["uje", "jte"]) || NOT_COUNTED.contains(&next) {
        return name_of_number;
    }

    // (v zadnjih petih letih, pred zadnjimi tremi leti: the preposition before the adjective;
    // ISSUES.md I-280. Of the 1478 numbers that SUK 1.1 has in words 1263 are read as they are
    // written there, 1191 before)
    let across = |tails: &[&str]| {
        let before = || t.prev_word(t.prev_word(start).begin).word;
        tails.iter().any(|tail| prev.ends_with(tail)).then(before)
    };
    let joined = if ["in", "ali", "ter"].contains(&prev) {
        governing_before(t, t.prev_word(start).begin)
    } else if let Some(before) = across(&["ih", "teh", "vseh"]) {
        // (s prejšnjih 40 na 20: from)
        let from = ["s", "z"].contains(&before.as_str());
        let governs = from || WITH_GENITIVE.contains(&before.as_str()) || WITH_LOCATIVE.contains(&before.as_str());
        governs.then(|| if from { "od".to_owned() } else { before })
    } else {
        across(&["imi", "temi", "vsemi"]).filter(|before| WITH_INSTRUMENTAL.contains(&before.as_str()))
    };
    let prev = joined.as_deref().unwrap_or(prev);
    let genitive = WITH_GENITIVE.contains(&prev);
    let locative = WITH_LOCATIVE.contains(&prev);
    let instrumental = WITH_INSTRUMENTAL.contains(&prev);
    let dative = WITH_DATIVE.contains(&prev);
    let before_instrumental_i = ["z", "s", "pred", "med"].contains(&prev);
    let tail = last_digit(next);
    let no_ending = !matches!(tail, b'a' | b'e' | b'i' | b'o' | b'u');
    let feminine_i = is_feminine_i(next);

    if five_plus {
        // 5 and above decline in the oblique cases (SP 2001 pét pêtih, petim,
        // petimi: "v petih urah", "priti s petimi sošolci"; sedmih, osmimi;
        // the compounds on their whole: pred enaindvajsetimi leti), while
        // sto and tisoč stay (stó stôtih tudi neskl., tísoč -- tudi -ih). In
        // the nominative and the accusative the noun phrase is in the genitive
        // plural anyway (pet novih hiš), so -ih and -ov say nothing there:
        // only a preposition, or the -ah, -eh, -ami, -imi no other case has.
        let ending = if ends(&["ami", "imi"]) {
            "imi" // s petimi prsti
        } else if ends(&["ah", "eh"]) || (locative && ends(&["ih"]) && !is_before_genitive(t, next, stop)) {
            "ih" // v petih urah, v petih dneh; po petih letih
        } else if dative && ends(&["am", "em"]) {
            "im" // k petim osebam
        } else if before_instrumental_i && tail == b'i' {
            "imi" // pred petimi leti
        } else if genitive && (no_ending || ["ljudi", "dni"].contains(&next)) {
            "ih" // do petih let, od petih ur, do petih dni
        } else {
            return None;
        };
        return Some(format!("{}{ending}", oblique_stem(last)));
    }

    if digit == 1 {
        // (ena hči, eno hčer, en oče, en finale; SSKJ² ôče -éta m, hčí hčére ž, máti mátere ž;
        // ISSUES.md I-248, I-249)
        let form = match tail {
            _ if FEMININE_NOMINATIVE.contains(&next) => "ena",
            _ if ["hčer", "mater"].contains(&next) && !genitive => "eno",
            _ if is_masculine_e(next) => "en",
            // v 1 novem oknu, z 1 novim oknom, od 1 novega okna (ISSUES.md I-280)
            // (odstavka 1 tega člena, številke 1 svetovnega tenisa: the number of the word before it;
            // 1 nega)
            _ if ends(&["ega"]) && noun_a_kind(next).is_none() => {
                let word = t.prev_word(start).word;
                let nouns = ["lega", "nega", "omega", "zadrega", "prisega"];
                if nouns.contains(&next) || !genitive && (!alone || next == "tega" || is_numbered(&word)) {
                    return None;
                }
                "enega"
            }
            // (v 1 sistemu)
            _ if ends(&["emu"]) && !next.strip_suffix('u').is_some_and(is_nominative_em) => "enemu",
            _ if locative && ends(&["em"]) && !is_nominative_em(next) => "enem",
            _ if instrumental && ends(&["im"]) => "enim",
            b'a' if genitive && joined.is_none() => "enega", // do enega leta
            b'e' if genitive => "ene",                       // od ene ure
            b'u' if locative => "enem",                      // v enem dnevu
            b'i' if locative => "eni",                       // v eni uri, na eni strani
            _ if instrumental && ends(&["om", "em"]) => "enim", // pred enim letom
            b'u' if dative => "enemu",
            b'i' if dative => "eni",
            // A masculine noun's animate accusative or a masculine or neuter
            // noun's genitive (videl sem enega otroka, the listener's example
            // of 2026-11-03), or a masculine nominative in -a (en kolega):
            // the generated table, for the number 1 alone (a year before a
            // verb, 2001 pooblastila, is not counting); ena knjiga otherwise
            b'a' => match if alone { noun_a_kind(next) } else { None } {
                Some(NounA::Genitive) => "enega",
                Some(NounA::Masculine) => "en",
                None => return None,
            },
            b'u' => return None,
            b'o' if MASCULINE_O.contains(&next) => "en",
            b'o' => "eno",
            // Ctrl+1 prikličite, soba za 2+1 osebe
            b'e' if is_command(next) || t.has_before(start, "+") => return None,
            // eno polje, eno vprašanje; cena ene ure
            b'e' => {
                if is_neuter_e(next, lowercase_word(&t.next_word(stop))) {
                    "eno"
                } else {
                    "ene"
                }
            }
            // en koš, en glavni; ena stvar
            _ if tail == b'i' || !feminine_i => "en",
            _ if ["za", "čez", "na", "skozi"].contains(&prev) => "eno", // za eno noč
            _ => return None,
        };
        return Some(form.into());
    }

    let n = digit - 2;
    // (not 2 sistema, Imam 2 doma, Igralec 2 nima, Kanal 2 drama)
    let of_other = || {
        noun_a_kind(next).is_some()
            || next.strip_suffix('a').is_some_and(is_nominative_em)
            || readings::is_finite_verb(&next.chars().collect::<Vec<_>>())
            || ["tema", "oprema", "shema", "dilema", "drama", "reklama", "klima", "zima", "mama"].contains(&next)
    };
    if digit == 2 && ends(&["ama", "oma", "ema", "ima"]) && !of_other() {
        return Some("dvema".into());
    }
    if ends(&["ami", "imi"]) {
        return Some(INSTRUMENTAL[n].into());
    }
    if ends(&["ah", "eh", "ih", "ov", "ev"]) {
        return Some(GENITIVE[n].into());
    }
    if dative && digit > 2 && ends(&["am", "em"]) {
        return Some(DATIVE[n].into());
    }
    // (z 10 ml vode in 2 minuti mešajte: a phrase of its own)
    if before_instrumental_i && tail == b'i' && !(joined.is_some() && digit == 2) {
        return Some(INSTRUMENTAL[n].into());
    }
    // (Brisanje 3 datotek: a genitive plural that no other case is spelled like)
    if genitive && (no_ending || ["ljudi", "dni"].contains(&next)) || is_genitive_plural(next) {
        return Some(GENITIVE[n].into());
    }

    if digit == 2 {
        return (matches!(tail, b'i' | b'e') && !MASCULINE_FORMS.contains(&next)).then(|| "dve".into());
    }
    // 3, 4
    (MASCULINE_JE.contains(&next) || (tail == b'i' && !feminine_i && !["dni", "leti", "uri", "ljudi"].contains(&next)))
        .then(|| MASCULINE[n].into())
}

/// The 2 of 2 in pol metra, by the gender of what is halved and by its case: dva in pol
/// metra (the tester, 2026-12-29; ISSUES.md I-329), dve in pol uri, po dveh in pol letih,
/// do dveh in pol ur. Until then it counted nothing and was the number's name, dve.
fn two_and_a_half(prev: &str, noun: &str) -> &'static str {
    let noun = noun.to_lowercase();
    let noun = noun.as_str();
    let ends = |tails: &[&str]| tails.iter().any(|tail| noun.ends_with(tail));
    if WITH_GENITIVE.contains(&prev) || ends(&["ih", "ah", "eh"]) {
        return "dveh";
    }
    if ["z", "s", "pred", "med"].contains(&prev) || ends(&["ama", "oma", "ema", "imi", "ami"]) {
        return "dvema";
    }
    if gender_of_a_half(noun) == Some(Gender::Masculine) { "dva" } else { "dve" }
}

/// The gender of a noun that a number and a half counts.
#[derive(Clone, Copy, PartialEq)]
enum Gender {
    Masculine,
    Feminine,
    Neuter,
}

/// The 1 of 1 in pol metra, in the gender of what is halved and in its case, as the 2 above
/// (I-338): en in pol metra (siParl: samo en in pol metra), ena in pol ure and traja eno in
/// pol ure, eno in pol leta, do enega in pol metra, pred eno in pol ure. SSKJ (*poldrugi*)
/// explains it the other way round, en meter in pol; the number stands before a noun in the
/// genitive only where it is written in figures.
fn one_and_a_half(case: Case, prev: &str, noun: &str) -> &'static str {
    const OF_TIME: [&str; 6] = ["traja", "trajajo", "trajal", "trajala", "trajalo", "čez"];
    let noun = noun.to_lowercase();
    // (Čaka 1 in pol. is the number's name)
    let Some(gender) = gender_of_a_half(&noun) else { return "ena" };
    let case = if OF_TIME.contains(&prev) { Case::Accusative } else { case };
    match (gender, case) {
        (Gender::Feminine, Case::Nominative) => "ena",
        (Gender::Feminine, Case::Accusative | Case::Instrumental) => "eno",
        (Gender::Feminine, Case::Genitive) => "ene",
        (Gender::Feminine, Case::Dative | Case::Locative) => "eni",
        (Gender::Masculine, Case::Nominative | Case::Accusative) => "en",
        (Gender::Neuter, Case::Nominative | Case::Accusative) => "eno",
        (_, Case::Genitive) => "enega",
        (_, Case::Dative) => "enemu",
        (_, Case::Locative) => "enem",
        (_, Case::Instrumental) => "enim",
    }
}

/// The gender of the noun in the genitive behind 1 in pol, 2 in pol: metra, ure, leta, kg, h.
fn gender_of_a_half(noun: &str) -> Option<Gender> {
    let neuter = |stem: &str| is_neuter_noun_o(&format!("{stem}o")) || is_neuter_e(&format!("{stem}e"), "");
    match noun.strip_suffix('a') {
        Some(stem) if neuter(stem) || noun == "jajca" => Some(Gender::Neuter),
        Some(_) => Some(Gender::Masculine),
        None if MASCULINE_UNITS.contains(&noun) => Some(Gender::Masculine),
        None => (noun.ends_with(['e', 'i']) || FEMININE_UNITS.contains(&noun)).then_some(Gender::Feminine),
    }
}

/// Whether a number names the word before it: člena 1, številke 1, v razredu 1.
fn is_numbered(word: &str) -> bool {
    #[rustfmt::skip]
    const STEMS: &[&str] = &[
        "številk", "stran", "različic", "verzij", "faz", "stopnj", "skupin", "sklop", "lig", "linij", "terminal",
        "raven", "ravn", "korak", "kategorij", "razred", "program", "kanal", "vrstic", "stolpec", "stolpc", "alinej",
        "sezon", "epizod", "cest", "tir", "peron", "modul", "opomb", "zavihek", "zavihk",
    ];
    const ENDINGS: [&str; 9] = ["", "a", "e", "i", "o", "u", "om", "em", "jo"];
    [DECIMAL_LABELS, STEMS]
        .iter()
        .flat_map(|stems| stems.iter())
        .any(|stem| word.strip_prefix(stem).is_some_and(|ending| ENDINGS.contains(&ending)))
}

/// Whether the noun behind the adjective `word`, which ends at `end`, is in the genitive plural:
/// na 640 bazičnih točk is the accusative of the number, v 24 sodelujočih državah the locative.
fn is_before_genitive(t: Text, word: &str, end: usize) -> bool {
    // (ob 25 milijonih evrov, po 35 tednih dvojčkov: the noun itself)
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "milijonih", "bilijonih", "tednih", "členih", "načinih", "telefonih", "romanih", "stadionih", "terminih",
        "bazenih", "zakonih", "kantonih", "balkonih", "vagonih",
    ];
    if NOUNS.contains(&word) {
        return false;
    }
    let noun = t.next_word(end);
    let plural = is_genitive_plural(noun.word) || noun.word.ends_with("ov") || noun.word.ends_with("ev");
    ["nih", "skih", "ških"].iter().any(|tail| word.ends_with(tail)) && noun.lowercase && plural
}

/// Whether a word without an ending is a genitive plural and nothing else: datotek, let, vprašanj,
/// sredstev (the commonest that are counted in SUK 1.1).
fn is_genitive_plural(word: &str) -> bool {
    #[rustfmt::skip]
    const WORDS: &[&str] = &[
        "let", "ur", "minut", "sekund", "datotek", "map", "točk", "skupin", "držav", "bank", "mest", "besed",
        "slik", "oseb", "vrst", "sprememb", "nalog", "knjig", "enot", "naprav", "pogodb", "vlog", "povezav",
        "stopinj", "ton", "nagrad", "delnic", "težav", "cen", "članic", "strank", "žensk", "zahtev", "ponudb",
        "hiš", "šol", "rastlin", "celic", "znamk", "zemljišč", "izjav", "cest", "številk", "zgodb", "ocen", "sob",
        "oken", "sporočil", "vsebin", "trgovin", "tablet", "vstopnic", "metod", "nog", "ekip", "ulic", "družin",
        "univerz", "kartic", "črk", "otrok", "podjetij", "obveznic", "posojil", "pravic", "naložb", "tekem",
    ];
    WORDS.contains(&word) || ["anj", "stev", "cij"].iter().any(|tail| word.ends_with(tail)) && word.len() > 5
}

/// The nominatives of the feminine r-stems, which look like other forms.
const FEMININE_NOMINATIVE: [&str; 2] = ["hči", "mati"];

/// Whether a word in -em is a masculine nominative: en sistem, prvi problem, prvi mehanizem.
fn is_nominative_em(word: &str) -> bool {
    #[rustfmt::skip]
    const NOUNS: &[&str] = &[
        "sistem", "podsistem", "ekosistem", "problem", "prevzem", "sprejem", "pojem", "najem", "sejem", "velesejem",
        "ritem", "odvzem", "prijem", "objem", "zajem", "modem", "ekstrem", "totem", "harem", "teorem", "tandem",
    ];
    NOUNS.contains(&word) || word.ends_with("izem")
}

/// Whether a word in -e is a masculine nominative: prvi oče, prvi polfinale.
fn is_masculine_e(word: &str) -> bool {
    word == "oče" || word.ends_with("finale")
}

/// The word that a number counts, past the adverbs before an adjective, and its end: 1 hudo
/// ranjen, 2 zelo veliki hiši (ISSUES.md I-244). The word `first`, which ends at `end`,
/// where that is no adverb or nothing counted follows it (1 malo kasneje).
fn past_adverbs<'a>(t: Text<'a>, first: &'a str, end: usize) -> (&'a str, usize) {
    #[rustfmt::skip]
    const ADVERBS: &[&str] = &[
        "hudo", "huje", "težko", "težje", "lažje", "zelo", "precej", "izjemno", "izredno", "popolnoma", "povsem", "čisto",
        "malo", "nekoliko", "posebej", "posebno", "smrtno", "življenjsko", "resno", "kritično", "visoko", "dobro",
        "slabo", "novo", "nedavno", "delno", "relativno", "razmeroma", "bistveno", "telesno", "duševno", "sveže",
        "drobno", "fino", "srednje",
        // (ISSUES.md I-280)
        "ročno", "trenutno", "samodejno", "začasno", "trajno", "enako", "naključno",
    ];
    // (1 zelo lep dan)
    const SHORT: [&str; 2] = ["lep", "nov"];
    #[rustfmt::skip]
    const LATER: &[&str] = &[
        "kasneje", "pozneje", "prej", "bolje", "slabše", "več", "manj", "bližje", "dlje", "hitreje", "počasneje",
        "nižje", "višje", "težje", "lažje", "pogosto", "redko", "hitro", "počasi", "dolgo", "daleč",
    ];
    let (mut word, mut stop) = (first, end);
    for _ in 0..3 {
        if !ADVERBS.contains(&word) {
            return (word, stop);
        }
        let behind = t.next_word(stop);
        let adverb = ADVERBS.contains(&behind.word);
        let no_noun = behind.word.len() < 4 && !SHORT.contains(&behind.word)
            || LATER.contains(&behind.word)
            || NOT_COUNTED.contains(&behind.word)
            || readings::is_finite_verb(&behind.word.chars().collect::<Vec<_>>());
        if !behind.lowercase || behind.begin == stop || no_noun && !adverb {
            break;
        }
        (word, stop) = (behind.word, behind.end);
    }
    (first, end)
}

/// Makes the last word of a number's words agree with what the number in
/// [start, end) of the text counts (see `agreeing_form()`).
pub(crate) fn agree(t: Text, start: usize, end: usize, words: &mut String) {
    // The number must end in a word of its own for 1 to 4: dvesto tri, not
    // trinajst or triindvajset
    let token = last_token(words);
    if let Some(form) = agreeing_form(t, start, end, &words[token..], token == 0) {
        say(words, token, &form);
    }
}

/// Whether a number with a unit is an object: after za, na, po, čez, skozi
/// (za 3 €, po 3 € kos) or after a verb's l-participle or stane, znaša
/// (plačal 3 €, stane 4 €, zvišali za 3 %); the subject otherwise (3 € je
/// malo, 3 % ljudi). Only 3 and 4 show the difference (tri evre, trije evri).
fn is_accusative_context(t: Text, prev_word: &Prev) -> bool {
    #[rustfmt::skip]
    const CLITICS: &[&str] = &[
        "sem", "si", "je", "sva", "sta", "smo", "ste", "so", "bo", "bom", "boš", "bova", "bosta", "bomo", "boste",
        "bodo", "bi", "ga", "jo", "mi", "ti", "mu", "ji", "nam", "vam", "jim", "jih", "se",
    ];
    #[rustfmt::skip]
    const BEFORE_OBJECT: &[&str] = &[
        "za", "na", "po", "čez", "skozi", "stane", "stanejo", "znaša", "znašajo", "velja", "veljajo",
        "dobi", "dobite", "dobim", "dobimo", "prejme", "prejmete", "prejmem", "plača", "plačate", "plačam",
        "plačamo", "plačajo", "zviša", "zniža", "zvišajo", "znižajo", "doda", "dodajte", "dodaj",
        "odbije", "odbijte", "prihrani", "prihranite", "prihranimo",
    ];
    const PARTICIPLE: &[&str] = &["al", "il", "el", "ala", "ila", "ali", "ili", "alo", "ilo", "ale", "ile"];
    let before_clitic;
    let mut prev = prev_word.word.as_str();
    if CLITICS.contains(&prev) {
        before_clitic = t.prev_word(prev_word.begin).word; // plačal sem 4 €
        prev = &before_clitic;
    }
    BEFORE_OBJECT.contains(&prev) || (prev.len() >= 4 && PARTICIPLE.iter().any(|tail| prev.ends_with(tail)))
}

/// The case a number with a unit's sign is in, by the word before it: od,
/// do, brez ... the genitive (do petih odstotkov), k, h, proti the dative,
/// pri, ob, o, v the locative (pri dvajsetih stopinjah Celzija), z, s, pred,
/// med, nad, pod the instrumental (s petimi evri), za, na, po and the verbs
/// of `is_accusative_context()` the accusative (za tri evre), the nominative
/// otherwise. A listener asked for the cases on 2026-11-03 ("do 5 %" do
/// petih odstotkov). For a range (od 5 do 10 %) `prev` is the word before
/// the first number.
pub(crate) fn unit_case(t: Text, prev: &Prev) -> Case {
    let word = prev.word.as_str();
    if WITH_GENITIVE.contains(&word) {
        Case::Genitive
    } else if WITH_DATIVE.contains(&word) {
        Case::Dative
    } else if ["pri", "ob", "o", "v"].contains(&word) {
        Case::Locative
    } else if word != "za" && WITH_INSTRUMENTAL.contains(&word) {
        Case::Instrumental
    } else if is_accusative_context(t, prev) {
        Case::Accusative
    } else {
        Case::Nominative
    }
}

/// Whether the phrase of the hour ends at `pos`. A letter that is not ASCII is
/// no such end: ob 1 šoli is ob eni šoli, not ob enih (ISSUES.md I-131).
fn is_punct_or_end(t: Text, pos: usize) -> bool {
    pos >= t.len()
        || matches!(t.at(pos), b'.' | b',' | b';' | b'!' | b'?' | b':' | b')' | b'\n' | b'\r' | b'"' | b'\'')
        || t.is_quotation(pos)
        || dash_at(t, pos)
}

/// Whether the period, comma or colon at `pos` ends the phrase of the number
/// before it: Pridem ob 5., Pridem ob 5, prav? (ISSUES.md I-194). Not the
/// ordinal's before a small letter (ob 5. uri), the separator of a time or a
/// decimal (ob 5.30), a comma before another number (ob 5, 6 in 7) or a sign
/// with a letter written on to it.
fn ends_phrase(t: Text, pos: usize) -> bool {
    let mut end = pos + 1;
    while t.at(pos) == b'.' && t.at(end) == b'.' {
        end += 1; // Pridem ob 5...
    }
    let next = t.skip_spaces(end);
    match t.at(end) {
        _ if end >= t.len() || next >= t.len() => true,
        b'\n' | b'\r' | b')' | b']' | b'"' | b'\'' => true,
        b' ' | b'\t' => !t.is_digit(next) && !(t.at(pos) == b'.' && t.lowercase_at(next)),
        _ => t.is_quotation(end),
    }
}

/// A number with a unit's sign: the noun in the form the number asks for,
/// the number agreeing with it (en odstotek, dva odstotka, trije odstotki,
/// štirje evri, pet odstotkov, enaindvajset odstotkov, sto en evro, ena
/// stopinja, dve stopinji, tri stopinje, pet stopinj Celzija, nič odstotkov),
/// both in the case the sentence asks for (`unit_case()`): the accusative
/// of an object (tri evre, štiri odstotke, eno stopinjo), the genitive (do
/// enega odstotka, do dveh, treh, petih odstotkov), the dative (k enemu evru,
/// k dvema evroma, k trem, petim evrom), the locative (pri eni stopinji, pri
/// dveh, treh, dvajsetih stopinjah) and the instrumental (z enim evrom, z
/// dvema evroma, s tremi, petimi evri; SP 2001 èn ênega ênemu, dvá dvéh dvéma,
/// tríje tréh trém trémi, pét pêtih pêtim pêtimi, odstótek -tka, évro -a,
/// stopínja -e). nič keeps the genitive plural in every case (SP nìč "pri
/// nič stopinj Celzija se led taja").
/// `number_only`: the words of the number alone, for the first number of a
/// range (od petih do desetih odstotkov).
pub(crate) fn count(r: &NumberReader, digits: &str, unit: &Unit, scale: &str, case: Case, number_only: bool) -> String {
    use Case::*;
    let mut words = r.number_to_words(digits);
    let clean = strip_zeros(digits);
    let fem = unit.feminine;
    let token = last_token(&words);
    let last = if ones_alone(clean) { last_digit(clean) } else { 0 };
    let (number, form): (Option<&str>, &str) = if clean == "0" {
        // nič with the genitive plural in every case (SP 2001 nìč "pri nič
        // stopinj Celzija se led taja")
        (None, unit.genitive_plural)
    } else if last == b'1' {
        match case {
            Nominative => (Some(if fem { "ena" } else { "en" }), unit.singular),
            Accusative => {
                (Some(if fem { "eno" } else { "en" }), if fem { unit.accusative_singular } else { unit.singular })
            }
            Genitive => (Some(if fem { "ene" } else { "enega" }), unit.genitive_singular),
            Dative => (Some(if fem { "eni" } else { "enemu" }), unit.dative_singular),
            Locative => (Some(if fem { "eni" } else { "enem" }), unit.dative_singular),
            Instrumental => (Some(if fem { "eno" } else { "enim" }), unit.instrumental_singular),
        }
    } else if last == b'2' {
        match case {
            Nominative | Accusative => (Some(if fem { "dve" } else { "dva" }), unit.dual),
            Genitive => (Some("dveh"), unit.genitive_plural),
            Locative => (Some("dveh"), unit.plural_locative),
            Dative | Instrumental => (Some("dvema"), unit.dual_dative),
        }
    } else if last == b'3' || last == b'4' {
        let three = last == b'3';
        match case {
            // The subject: trije evri; the object of a verb or of za, na,
            // po: tri evre
            Nominative => ((!fem).then_some(if three { "trije" } else { "štirje" }), unit.plural),
            Accusative => (None, unit.accusative_plural),
            Genitive => (Some(if three { "treh" } else { "štirih" }), unit.genitive_plural),
            Dative => (Some(if three { "trem" } else { "štirim" }), unit.plural_dative),
            Locative => (Some(if three { "treh" } else { "štirih" }), unit.plural_locative),
            Instrumental => (Some(if three { "tremi" } else { "štirimi" }), unit.plural_instrumental),
        }
    } else {
        // 5 and above, the teens, the tens, the compounds (SP 2001 pét pêtih
        // pêtim pêtimi, the compounds on their whole), nič, sto, tisoč and
        // the milijon words, which stay (stó stôtih tudi neskl.)
        let (ending, form) = match case {
            Genitive => ("ih", unit.genitive_plural),
            Locative => ("ih", unit.plural_locative),
            Dative => ("im", unit.plural_dative),
            Instrumental => ("imi", unit.plural_instrumental),
            _ => ("", unit.genitive_plural),
        };
        let last_word = &words[token..];
        if !ending.is_empty() && is_five_plus(last_word) {
            let declined = format!("{}{ending}", oblique_stem(last_word));
            say(&mut words, token, &declined);
        }
        (None, form)
    };
    if let Some(number) = number {
        say(&mut words, token, number);
    }
    if number_only { words } else { format!("{words} {form}{scale}") }
}

/// The first number of a range (od 5 do 10 let, 2 do 3 ure, 1 do 5
/// kilogramov, med 4 in 8 milijonov): the second agrees with the noun
/// (`agree()`), and the first takes the second's case: the same
/// oblique case (od petih do desetih let, starosti dveh do treh let, med
/// dvema in tremi leti, od enega do petih kilogramov), or the plain form when
/// the second is in the nominative or the accusative, because the noun's
/// ending then belongs to the second number (dve do tri ure, ena do dva
/// litra, štiri in osem milijonov; dva and en before a masculine genitive
/// plural in -ov, -ev: dva do pet kilogramov). `right_words` are the second
/// number's words, `prev` the word before the first, `noun` the lowercase
/// word after the second.
fn range_left(r: &NumberReader, digits: &str, right_words: &str, prev: &str, noun: &str) -> String {
    const GENITIVE: [&str; 5] = ["", "", "dveh", "treh", "štirih"];
    const DATIVE: [&str; 5] = ["", "", "dvema", "trem", "štirim"];
    const INSTRUMENTAL: [&str; 5] = ["", "", "dvema", "tremi", "štirimi"];
    // tri mesece looks like tri ure
    const MASCULINE_ACCUSATIVE: [&str; 5] = ["mesece", "tedne", "dneve", "otroke", "kose"];
    let mut words = r.number_to_words(digits);
    let token = last_token(&words);
    let last = words[token..].to_owned();
    let right = &right_words[last_token(right_words)..];
    let digit = small_digit(&last);
    let five_plus = digit == 0 && is_five_plus(&last);

    let case = if right.ends_with("mi") || (right == "dvema" && !WITH_DATIVE.contains(&prev)) {
        Case::Instrumental // tremi, štirimi, petimi
    } else if right.ends_with("ih") || right.ends_with("eh") {
        if WITH_LOCATIVE.contains(&prev) { Case::Locative } else { Case::Genitive }
    } else if right == "dvema" || (right.ends_with("im") && right != "enim") {
        Case::Dative
    } else {
        Case::Nominative
    };
    // The noun's gender for 1 and 2: masculine and neuter before a genitive
    // plural in -ov, -ev, let, dni, mest and a masculine unit's abbreviation
    // (km, kg), feminine otherwise (ur, hiš, minut)
    let masculine = noun.ends_with("ov")
        || noun.ends_with("ev")
        || ["let", "dni", "mest"].contains(&noun)
        || MASCULINE_UNITS.contains(&noun.to_ascii_lowercase().as_str());
    let one = |masculine_form: &'static str, feminine_form: &'static str| {
        if masculine { masculine_form } else { feminine_form }
    };
    // 1 and 2 agree with the noun's gender (SSKJ² and SP 2001 èn êna êno, dvá
    // dvé dvé), and the noun stands in the form the right number asks for:
    // dva, trije, štirje say masculine (en do dva meseca); a neuter noun is
    // in -i after dve (eno do dve leti), in -a after tri, štiri (eno do tri
    // leta), without an ending after pet (eno do pet let); ISSUES.md I-125
    let stem = |tail: &str| noun.strip_suffix(tail).is_some_and(|stem| is_neuter_noun_o(&format!("{stem}o")));
    let neuter = match right {
        "dve" => stem("i"),
        "tri" | "štiri" => noun.ends_with('a') && noun_a_kind(noun) != Some(NounA::Masculine),
        _ => is_five_plus(right) && stem(""),
    };
    let masculine_one =
        (masculine && !neuter) || ["dva", "trije", "štirje"].contains(&right) || MASCULINE_ACCUSATIVE.contains(&noun);
    let form = match case {
        Case::Nominative if digit == 1 && neuter => "eno".to_owned(),
        Case::Nominative if digit == 1 && masculine_one => "en".to_owned(),
        // The accusative of the feminine: za eno do dve uri
        Case::Nominative if digit == 1 && ["za", "čez", "skozi", "na", "v"].contains(&prev) => "eno".to_owned(),
        Case::Nominative if digit == 2 && (neuter || !masculine) && token == 0 => "dve".to_owned(),
        Case::Nominative => return words,
        Case::Instrumental if five_plus => format!("{}imi", oblique_stem(&last)),
        Case::Dative if five_plus => format!("{}im", oblique_stem(&last)),
        _ if five_plus => format!("{}ih", oblique_stem(&last)),
        // sto, tisoč, the milijon words stay
        _ if digit == 0 => return words,
        Case::Genitive => if digit == 1 { one("enega", "ene") } else { GENITIVE[digit] }.to_owned(),
        Case::Locative => if digit == 1 { one("enem", "eni") } else { GENITIVE[digit] }.to_owned(),
        Case::Dative => if digit == 1 { one("enemu", "eni") } else { DATIVE[digit] }.to_owned(),
        Case::Instrumental => if digit == 1 { one("enim", "eno") } else { INSTRUMENTAL[digit] }.to_owned(),
        Case::Accusative => return words,
    };
    say(&mut words, token, &form);
    words
}

/// Whether a word is a verb in the first or the second person, which looks like a noun
/// without an ending: delam, grem, pošiljamo, veš.
fn is_first_person(word: &str) -> bool {
    const NOUNS: [&str; 10] =
        ["sejem", "najem", "režim", "pojem", "zajem", "objem", "prejem", "odjem", "demo", "okoliš"];
    ["am", "em", "im", "mo", "š"].iter().any(|tail| word.ends_with(tail))
        && !NOUNS.contains(&word)
        && readings::is_finite_verb(&word.chars().collect::<Vec<_>>())
}

/// Where the phrase ends that says by what the ordinal ranks, right behind its period:
/// 3. po velikosti mesto, 2. po vrsti, 4. po številu prebivalcev (ISSUES.md I-184).
fn ranking_end(t: Text, after: usize) -> Option<usize> {
    #[rustfmt::skip]
    const RANKINGS: &[&str] = &[
        "vrsti", "velikosti", "številu", "številčnosti", "pomembnosti", "pomenu", "moči", "višini", "dolžini", "širini",
        "globini", "starosti", "površini", "gostoti", "teži", "hitrosti", "vrednosti", "priljubljenosti", "bogastvu",
        "obsegu", "razvitosti", "uspešnosti", "kakovosti", "pogostosti", "prometu", "ceni", "porabi", "proizvodnji",
        "izvozu", "rangu",
    ];
    let po = t.next_word(after);
    let by = t.next_word(po.end);
    if po.word != "po" || by.begin == po.end || !RANKINGS.contains(&by.word) {
        return None;
    }
    let of = t.next_word(by.end);
    let many = ["prebivalcev", "članov", "glasov", "točk", "uporabnikov", "osvojenih"];
    let counted = by.word == "številu" && of.begin > by.end && many.contains(&of.word);
    Some(if counted { of.end } else { by.end })
}

/// The ending of an ordinal before the phrase of `ranking_end()`, which ends at
/// `phrase`: that before the noun behind it (3. po velikosti mesto), else in agreement
/// with what is ranked (Ona je 2. po vrsti).
fn ranked_ending(t: Text, prev: &Prev, phrase: usize) -> &'static str {
    let noun = t.next_word(phrase);
    let word = if noun.begin > phrase { noun.word.to_lowercase() } else { String::new() };
    if word.len() > 2 && !readings::is_finite_verb(&word.chars().collect::<Vec<_>>()) {
        let ending = ordinal_ending(&prev.word, &word, lowercase_word(&t.next_word(noun.end)));
        if !ending.is_empty() {
            return ending;
        }
    }
    const COPULAS: [&str; 12] = ["je", "ni", "sem", "si", "bila", "bilo", "biti", "bo", "šele", "samo", "že", "tudi"];
    let mut subject = (prev.word.clone(), prev.begin, prev.capital);
    for _ in 0..3 {
        match subject.0.as_str() {
            "bil" => return "i",
            "bila" => return "a",
            "bilo" => return "o",
            word if COPULAS.contains(&word) => {
                let before = t.prev_word(subject.1);
                subject = (before.word, before.begin, before.capital);
            }
            _ => break,
        }
    }
    let word = subject.0.as_str();
    match last_digit(word) {
        _ if WITH_GENITIVE.contains(&word) => "ega",
        _ if WITH_LOCATIVE.contains(&word) => "em",
        b'a' if noun_a_kind(word).is_none() => "a",
        // (Marko je 3. po vrsti)
        b'o' if word != "to" && !(subject.2 && word.ends_with("ko")) => "o",
        _ => "i",
    }
}

/// A Slovenian ordinal before a lowercase word: "1. mesto" prvo mesto,
/// "na 1. mestu" na prvem mestu, "v 21. stoletju" v enaindvajsetem stoletju,
/// "7. oktober" sedmi oktober, "7. oktobra" sedmega oktobra, "v 90. letih"
/// v devetdesetih letih, "1. stran" prva stran, "3. člen" tretji člen. The
/// ending comes from the noun's ending and the preposition before the number
/// (`ordinal_ending()`); "" where nothing is counted, and the cardinal
/// stays. [start, end) are the digits, `after` the position after the period.
pub(crate) fn ordinal_before(r: &NumberReader, t: Text, start: usize, end: usize, after: usize) -> String {
    let number = t.str(start, end);
    let next = t.next_word(after);
    if number.is_empty()
        || strip_zeros(number) == "0"
        || next.word.is_empty()
        || next.word.bytes().any(|b| b.is_ascii_digit())
    {
        return String::new();
    }
    let prev = t.prev_word(start);
    let noun = counted_word(t, after);
    let following = t.next_word(noun.end);
    let before = prev.word.as_str();
    let mut ending = if let Some(shared) = t.shared_noun(after, JOINING) {
        shared_ending(before, shared)
    } else if let Some(shared) =
        t.noun_of_next(after, &["na", "v"]).filter(|_| ["s", "z", "iz", "od"].contains(&before))
    {
        // s 24. na 25. december, iz 2. v 3. razred (ISSUES.md I-182)
        if shared.ends_with('o') && !is_neuter_noun_o(shared) || is_feminine_i(shared) { "e" } else { "ega" }
    } else if let Some(phrase) = ranking_end(t, after) {
        ranked_ending(t, &prev, phrase)
    } else if is_first_person(noun.word) {
        // Od 1. delam od doma, V petek 5. grem domov: the day; else nothing counted
        // (ISSUES.md I-181)
        const DAYS: [&str; 9] = ["od", "do", "ponedeljek", "torek", "sredo", "četrtek", "petek", "soboto", "nedeljo"];
        match before {
            "ob" => "i", // ob šesti končam
            _ if DAYS.contains(&before) => "ega",
            _ => "",
        }
    } else {
        ordinal_ending(before, noun.word, lowercase_word(&following))
    };
    if ending.is_empty() {
        return String::new();
    }
    // A year with leta is the genitive of time (1958. leta debitiral: tisoč
    // devetsto oseminpetdesetega leta), a decade the plural (80. leta)
    if ending == "a" && next.word == "leta" && end - start == 4 {
        ending = "ega";
    }
    ordinal(r, number, ending)
}

/// A date without a year at `pos`: 7. 10., 7.10., 05.03. (sedmega desetega);
/// not before a year (the shared path), not in an enumeration (1. 2. in 3.
/// mesto), unless another date follows the conjunction (od 1. 12. do 5.
/// 12., 7. 10. in 8. 10.) or the day and the month are written together
/// (od 1.12. do 5.12.). The words and the end of what they take.
/// `ending`: "ega" for the date something happens on, "i" for the day a
/// sentence names (`names_the_day()`).
fn short_date(r: &NumberReader, t: Text, pos: usize, ending: &str) -> Option<(String, usize)> {
    let date = t.parse_day_month(pos)?;
    // Ocena je 4.5., slika 3.4. prikazuje: the point of a decimal
    if date.month == date.day_end + 1 && is_labelled(t, pos, date.month_end + 1) {
        return None;
    }
    let next = t.next_word(date.month_end + 1);
    if next.lowercase
        && ["in", "ali", "do", "ter", "oziroma", "pa"].contains(&next.word)
        && date.month != date.day_end + 1
        && !t.date_at(t.skip_spaces(next.end))
    {
        return None;
    }
    let mut words = join_parts([
        ordinal(r, t.str(pos, date.day_end), ending),
        ordinal(r, t.str(date.month, date.month_end), ending),
    ]);
    if let Some(second) = t.next_date_after_slash(date.month_end) {
        return Some((words + &part_break(), second)); // v noči 31.12./1.1.
    }
    // The final period is silent before a lowercase word, as the period
    // of "7. oktobra" is; before anything else it ends the sentence
    // or the hour (Seja bo 5.10. 17:00)
    if !next.lowercase && !t.is_time_or_score(next.begin) {
        return Some((words, date.month_end));
    }
    if next.begin <= date.month_end + 1 {
        words.push(' ');
    }
    Some((words, date.month_end + 1))
}

/// Two dates that a dash joins at `i` after the word `prev`, both in the genitive, and
/// the end of what they take: petega desetega do dvanajstega desetega. Without the
/// period behind the first month (5.10-12.10.) only behind od or with an en dash, and
/// with a month of one digit (od 1.7-31.8. v galeriji) only behind od where the
/// sentence goes on: a decimal's last period ends it.
fn dates(r: &NumberReader, t: Text, i: usize, prev: &str) -> Option<(String, usize)> {
    let range = t.date_range(i)?;
    let (left, begin) = (&range.left, range.begin);
    let of_year = t.parse_date(begin);
    let goes_on = || of_year.is_some() || t.next_word(t.digits_end(t.digits_end(begin) + 1) + 1).lowercase;
    let told = match left[..] {
        [_, _, _] => true,
        _ if range.dotted => true,
        [_, month] if month.len() == 1 => prev == "od" && goes_on(),
        _ => prev == "od" || begin >= 3 && dash_at(t, begin - 3),
    };
    // (95 % IZ 1.02–1.08.)
    let interval = ["iz", "ci", "or", "rr", "hr", "sd", "interval", "razpon"].contains(&prev.to_lowercase().as_str());
    if !told || left.len() == 2 && (interval || is_labelled(t, i, begin) || t.is_version(i)) {
        return None;
    }
    let (right, end) = match of_year {
        Some((end, groups)) => (r.date_to_words(&groups), end),
        None => short_date(r, t, begin, "ega")?,
    };
    let first = match left[..] {
        [day, month, year] => r.date_to_words(&[day, month, year]),
        _ => join_parts([ordinal(r, left[0], "ega"), ordinal(r, left[1], "ega")]),
    };
    Some((first + " do " + &right, end))
}

/// Danes je 16. 4. 2026 names the day: the nominative, šestnajsti četrti (a
/// listener's report of 2026-11-17, who also said that Danes smo 16. 4. 2026
/// is right in the genitive, šestnajstega četrtega; SP 2001 has both
/// patterns in its entries, pêti: "~ega januarja <5.>" for the date of an
/// event). As in Croatian, only after the words that name a day and the verb
/// "is": Rodil se je 16. 4. says when, the genitive.
fn names_the_day(t: Text, prev: &Prev) -> bool {
    const DAYS: &[&str] = &["danes", "jutri", "včeraj", "pojutrišnjem", "predvčerajšnjim", "datum", "to", "dan"];
    let before = t.prev_word(prev.begin);
    match prev.word.as_str() {
        "je" | "bo" => DAYS.contains(&before.word.as_str()),
        // Včeraj je bil 15. 4.
        "bil" => before.word == "je" && DAYS.contains(&t.prev_word(before.begin).word.as_str()),
        _ => false,
    }
}

/// The words after a clock time written with a period.
const AFTER_TIME: &[&str] =
    &["h", "ura", "ure", "uri", "uro", "ur", "zjutraj", "zvečer", "dopoldne", "popoldne", "ponoči", "opoldne"];

/// The words before a clock time written with a period.
const BEFORE_TIME: &[&str] = &["ob", "od", "do", "med", "okoli", "okrog", "približno", "točno", "ure", "uri", "ura"];

/// The words before opening hours, and the days.
#[rustfmt::skip]
const TIME_WORDS: &[&str] = &[
    "čas", "odprto", "odprt", "odprta", "urnik", "termin", "ponedeljek", "torek", "sreda", "sredo", "četrtek",
    "petek", "sobota", "soboto", "nedelja", "nedeljo", "dan", "dni", "delavnik", "delavnikih", "pon", "tor", "sre",
    "čet", "pet", "sob", "ned", "petka", "sobote", "nedelje", "izmena", "izmeni", "dežurstvo", "dežurna", "dežuren",
];

/// Whether a word, in small letters, stands before a clock time or opening hours.
fn is_time_word(word: &str) -> bool {
    BEFORE_TIME.contains(&word) || TIME_WORDS.contains(&word)
}

/// ½ skodelice, 1½ kg, ¾ ure, x², 5 ‰ (SSKJ² pól, četŕt, promíl; the names of the spelled
/// signs in `words.rs`).
pub(crate) static SIGNS: SignWords = SignWords {
    fractions: [('½', "pol"), ('¼', "četrt"), ('¾', "tri četrt"), ('⅓', "tretjina"), ('⅔', "dve tretjini")],
    and: "in",
    half: "pol",
    squared: "na kvadrat",
    cubed: "na tretjo",
    per_mille: ["promil", "promila", "promili", "promilov", "promila"],
};

/// How a range is known whose dash has blanks around it.
pub(crate) static RANGES: RangeWords = RangeWords {
    between: &[("od", ""), ("med", "in")],
    declines_units: true,
    is_time: is_time_word,
    after_time: AFTER_TIME,
    is_month: is_month_genitive,
    names_month: is_month,
    short_months: SHORT_MONTHS,
};

/// Whether the numbers with a period at `i` and, behind a hyphen or a dash, at `begin`
/// are clock times: a word of time stands behind them (8.30-16.00 ure) or before them
/// (Delovni čas: 8.30-10.00), or an en dash joins them, and they look like times; not
/// 1.50-2.50 evra, CI 1.07–1.19.
fn period_times(t: Text, i: usize, begin: usize) -> bool {
    // (from midnight too: od 0.00-24.00)
    let time_at = |pos: usize| {
        let end = t.digits_end(pos);
        let midnight = end == pos + 1 + usize::from(t.has(pos, "00")) && small_value(t.str(pos, end)) == 0;
        let minutes = t.str(end + 1, end + 3);
        let written = matches!(t.at(end), b'.' | b':') && t.digits_end(end + 1) == end + 3;
        let written = written && small_value(minutes) < 60 && !t.is_separator_between_digits(end + 3);
        clock_time_at(t, pos).or((midnight && written).then_some((end + 3, "0", minutes)))
    };
    let (Some((_, left_hours, left)), Some((end, right_hours, right))) = (time_at(i), time_at(begin)) else {
        return false;
    };
    let next = t.next_word(end);
    if next.lowercase && AFTER_TIME.contains(&next.word) {
        return true;
    }
    let round = |minutes: &str| minutes.ends_with(['0', '5']);
    let mixed = t.at(t.digits_end(i)) != t.at(t.digits_end(begin));
    // (from 0.00 to 24.00, but not 0.02-0.03)
    let hour = left_hours != "0" || left == "00" && right_hours != "0" || small_value(right_hours) > 3;
    let dash = dash_at(t, t.digits_end(i) + 3);
    let told = dash || mixed || t.behind_date(i) || t.behind_time_word(i, |word| is_time_word(&word.to_lowercase()));
    // (Vlak Ljubljana–Maribor: 6.12–8.48, but razpon 6.12–8.48, IZ 5.07–6.19)
    let prev = t.prev_word(i).word;
    let exact = dash
        && small_value(left_hours) > 4
        && small_value(right_hours) >= small_value(left_hours)
        && !["iz", "ci", "interval", "razpon", "or", "rr", "hr"].contains(&prev.to_lowercase().as_str());
    told && (round(left) && round(right) || exact) && hour && !is_measured(t, end)
}

/// The words before a telephone number and other numbers that are no amount.
#[rustfmt::skip]
const TELEPHONE: &[&str] = &[
    "telefon", "telefonu", "telefona", "tel", "telefonska", "telefonski", "faks", "faksu", "gsm", "mobitel",
    "mobitelu", "številka", "številki", "številko", "št", "račun", "računu", "trr", "iban",
    "pošta", "poštna", "sklic", "klic", "pokličite", "pokliči",
];

/// Whether what stands behind a range that ends at `pos` measures it: a unit's sign or
/// abbreviation, or its name (5 °C, 200 ml, 120 km/h, 20 let).
fn is_measured_range(t: Text, pos: usize) -> bool {
    #[rustfmt::skip]
    const OTHER_UNITS: &[&str] = &[
        "lm", "nm", "V", "kV", "mA", "Ah", "mAh", "VA", "kVA", "kos", "kcal", "kJ", "ha", "Nm", "ppm", "K", "mmol",
        "Mbps", "dB", "KM",
    ];
    #[rustfmt::skip]
    const NAMES: &[&str] = &[
        "let", "leti", "ur", "uri", "ure", "minut", "minute", "sekund", "dni", "tednov", "mesecev", "evrov", "metrov",
        "kilometrov", "gramov", "kilogramov", "litrov", "stopinj", "odstotkov", "centimetrov", "milimetrov",
    ];
    let next = t.next_word(pos);
    let small = next.word.to_ascii_lowercase();
    unit_at(t, pos).is_some()
        || is_measured(t, pos)
        || OTHER_UNITS.contains(&next.word)
        || [MASCULINE_UNITS, FEMININE_UNITS].iter().any(|units| units.contains(&small.as_str()))
            && !is_preposition_s(t, &next)
        || next.lowercase && (NAMES.contains(&next.word) || AFTER_TIME.contains(&next.word))
}

/// Whether two numbers of three digits that a hyphen joins are a range, for the second of
/// which, ending at `pos`, a unit or a counted noun follows: 200-250 ml, 150-200 ljudi.
/// Behind a `name` only a unit tells it.
fn is_counted_range(t: Text, pos: usize, name: bool) -> bool {
    let next = t.next_word(pos);
    let counted = next.begin > pos
        && next.lowercase
        && (["ov", "ev"].iter().any(|tail| next.word.ends_with(tail))
            || ["ljudi", "oseb", "strani", "besed", "hiš", "vstopnic", "držav", "znamk", "knjig"].contains(&next.word));
    is_measured_range(t, pos) || !name && counted
}

/// Whether an en dash or an em dash stands at `pos`.
fn dash_at(t: Text, pos: usize) -> bool {
    t.has(pos, "\u{2013}") || t.has(pos, "\u{2014}")
}

/// The Slovenian constructs at position `i` (a digit) that the shared loop
/// does not know: a minus, a time after "ob", a range, a date without a year,
/// thousands with spaces, a number compounded with a word (2-krat, 2-letni),
/// a unit's noun. Writes the words into `out` and returns the end of what it
/// consumed, or nothing to leave the number to the shared paths. `in_range`:
/// the right side of a range, whose context the left side has already read.
pub(crate) fn number_at(r: &NumberReader, t: Text, i: usize, out: &mut Out, in_range: bool) -> Option<usize> {
    let length = t.len();
    let end = t.digits_end(i);
    let digits = t.str(i, end);
    let leading_zero = t.at(i) == b'0' && end - i > 1;
    let value = small_value(digits);
    let prev = t.prev_word(i);
    let two_minutes_after = |pos: usize| pos + 2 < length && t.digits_end(pos + 1) == pos + 3;
    let unit_words = |out: &mut Out, digits: &str, (unit, unit_end, scale): UnitAt| {
        out.push_str(&count(r, digits, unit, scale, unit_case(t, &prev), false));
        Some(unit_end)
    };

    if !in_range {
        read_glued_minus(t, i, out);
    }
    if t.is_ip_address(i) {
        return None; // group by group
    }

    // Two dates that a dash joins: od 5.10-12.10. v galeriji, od 1.7–31.8.2026
    if !in_range && let Some((words, stop)) = dates(r, t, i, &prev.word) {
        out.push_str(&words);
        return Some(stop);
    }

    // A leading zero is read digit by digit by the shared path (007, 01),
    // except in a date without a year written with one: 05.03., 07. 10.,
    // and in a clock time with a colon, which goes on to the clock times
    // below as without the zero (ob 08:00 ob osmih, ob 08:00 uri ob osmi uri)
    let colon_time = end - i == 2 && t.at(end) == b':' && t.parse_time(i).is_some();
    // (and in a range of two times with a period: 08.00-16.00 ure)
    let period_time = end - i == 2
        && t.at(end) == b'.'
        && two_minutes_after(end)
        && (in_range || t.behind_dash(end + 3).is_some_and(|begin| period_times(t, i, begin)));
    if leading_zero && !colon_time && !period_time {
        let nominative = !in_range && names_the_day(t, &prev);
        // A full date with a leading zero that names the day: Danes je
        // 07.10.2026 is the nominative, as without the zero
        if nominative
            && end - i == 2
            && let Some((date_end, groups)) = t.parse_date(i)
        {
            out.push_str(&join_parts([
                ordinal(r, groups[0], "i"),
                ordinal(r, groups[1], "i"),
                r.number_to_words(groups[2]),
            ]));
            return Some(date_end);
        }
        let ending = if nominative { "i" } else { "ega" };
        let (words, stop) = short_date(r, t, i, ending).filter(|_| !in_range && end - i == 2)?;
        out.push_str(&words);
        return Some(stop);
    }

    // A clock time after a preposition of time without ura: ob 8:30 ob osmih
    // trideset, do 17:00 do sedemnajste, pred 10:00 pred deseto
    if !in_range && let Some(stop) = hour_after_preposition(r, t, i, &prev, out) {
        return Some(stop);
    }

    // A range of two times: 8.30–16.00, 8:30–16:00, 8:30-16:00 (ISSUES.md I-156)
    if !in_range && matches!(t.at(end), b'.' | b':') && two_minutes_after(end) {
        let left_stop = end + 3;
        let times = t.clock_range(i);
        if let Some(([left, right], stop)) = &times
            && left.len() == 3
        {
            out.push_str(&(r.time_to_words(left) + &Link::Dash.join() + &r.time_to_words(right)));
            return Some(*stop);
        }
        let begin = t
            .behind_dash(left_stop)
            .filter(|&begin| t.is_digit(begin) && (times.is_some() || period_times(t, i, begin)));
        if let Some(begin) = begin {
            let right_end = t.digits_end(t.digits_end(begin) + 1);
            let (mut left, mut right) = (Out::default(), Out::default());
            if number_at(r, t, i, &mut left, true) == Some(left_stop)
                && let Some(stop) = number_at(r, t, begin, &mut right, true)
            {
                // (od 8.00-19.30 ure: a whole hour as the ordinal, od osme)
                let ending = match prev.word.as_str() {
                    "od" => "e",
                    "med" => "o",
                    _ => "",
                };
                let whole = t.str(end + 1, left_stop) == "00" && ura_after(t, right_end).is_some();
                if whole && !ending.is_empty() && value > 1 {
                    out.push_str(&ordinal(r, digits, ending));
                } else {
                    out.0.extend(left.0);
                }
                out.push_str(if prev.word == "med" { " in " } else { " do " });
                out.0.extend(right.0);
                return Some(stop);
            }
        }
    }

    // A full date is read by the shared path, in the genitive; the day a
    // sentence names here, in the nominative, its year the same cardinal
    let nominative_date = !in_range && names_the_day(t, &prev);
    if let Some((date_end, groups)) = t.parse_date(i) {
        if !nominative_date {
            return None;
        }
        out.push_str(&join_parts([
            ordinal(r, groups[0], "i"),
            ordinal(r, groups[1], "i"),
            r.number_to_words(groups[2]),
        ]));
        return Some(date_end);
    }

    // A clock time with a colon: ob 17:00 is ob sedemnajstih, but ob 17:00
    // uri ob sedemnajsti uri and ob 10:30 uri ob deseti uri in trideset
    // minut; 24:00 is a time too (parse_time() stops at 23)
    if let Some((time_end, groups)) = t.parse_time(i) {
        if groups.len() == 2
            && let Some(stop) = hour_before_ura(r, t, (i, end, end + 3), groups[1], &prev.word, in_range, out)
        {
            return Some(stop);
        }
        if prev.word == "ob" && groups.len() == 2 && groups[1] == "00" && value >= 1 {
            out.push_str(hour_locative(value));
            return Some(t.digits_end(end + 1));
        }
        if in_range {
            out.push_str(&r.time_to_words(&groups));
            return Some(time_end);
        }
        return None;
    }
    if digits == "24" && t.has(end, ":00") && !t.is_digit(end + 3) && t.at(end + 3) != b':' {
        if let Some(stop) = hour_before_ura(r, t, (i, end, end + 3), "00", &prev.word, in_range, out) {
            return Some(stop);
        }
        if prev.word == "ob" {
            out.push_str("štiriindvajsetih");
        } else {
            out.push_str(&format!("štiriindvajset{}nič nič", part_break()));
        }
        return Some(end + 3);
    }

    // A clock time written with a period, the Slovenian way (SP 2001: ob
    // 8.30, ob 17.00): h or hh, a period, two minute digits, in the context
    // of a time: after ob, od, do, med, okoli, okrog, or before h, ura, ure,
    // uri, uro, ur, zjutraj, zvečer, dopoldne, popoldne, ponoči (za 23.35 uro
    // is za triindvajseto uro in petintrideset minut). Without it 3.14 and
    // 3.2 stay what they were. A period after it with a possible month
    // inside (7.10.) is the date, unless ob stands before it.
    if end - i <= 2 && (0..=24).contains(&value) && t.at(end) == b'.' && two_minutes_after(end) {
        let minutes = t.str(end + 1, end + 3);
        let mm = small_value(minutes);
        let after = end + 3;
        let glued_more = matches!(t.at(after), b'.' | b',') && t.is_digit(after + 1);
        let colon_after = t.is_colon_in_number(after);
        let next = t.next_word(after);
        let date_like = t.at(after) == b'.' && prev.word != "ob" && (1..=12).contains(&mm) && (1..=31).contains(&value);
        // ura je 8.30
        let after_ura = (prev.word == "je" || prev.word == "bo")
            && prev.ahead >= 3
            && t.bytes(prev.ahead - 3, prev.ahead).eq_ignore_ascii_case(b"ura")
            && (prev.ahead == 3 || !t.is_word(prev.ahead - 4));
        let context = in_range
            || BEFORE_TIME.contains(&prev.word.as_str())
            || t.behind_date(i) && !is_measured(t, after)
            || after_ura
            || (next.lowercase && AFTER_TIME.contains(&next.word) && next.begin <= after + 1);
        // (od 0.02-0.03 mg)
        let context = context && (in_range || t.decimal_range(i).is_none());
        if mm <= 59 && (value < 24 || mm == 0) && !glued_more && !colon_after && !date_like && context {
            if let Some(stop) = hour_before_ura(r, t, (i, end, after), minutes, &prev.word, in_range, out) {
                return Some(stop);
            }
            if prev.word == "ob" && mm == 0 && value >= 1 {
                out.push_str(hour_locative(value));
            } else {
                out.push_str(&r.time_to_words(&[digits, minutes]));
            }
            return Some(after);
        }
    }

    // 5. a in 5. b razreda; 1., 2. in 3. razred, 24./25. decembra; 5 °C–10 °C; 0,5-1 ml
    if !in_range {
        if let Some(classes) = t.class_chain(i, JOINING) {
            let following = t.next_word(t.next_word(classes.end).end);
            let ending = ordinal_ending(&prev.word, classes.noun, lowercase_word(&following));
            if !ending.is_empty() {
                out.push_str(&classes.words(|number| ordinal(r, number, ending)));
                return Some(classes.end);
            }
        }
        // (every ordinal has its period here: 3:1, 5. in 6. tekma)
        if let Some(chain) = t.ordinal_chain(i, JOINING).filter(|chain| !chain.plain)
            && let Some((words, stop)) = chain_words(r, t, i, &chain)
        {
            out.push_str(&words);
            return Some(stop);
        }
        // (v razmerju 30 %-70 %: two shares)
        let governor = if ["je", "znaša"].contains(&prev.word.as_str()) {
            t.prev_word(prev.begin).word
        } else {
            prev.word.clone()
        };
        /// Posest žoge: 45 %-55 %, Rezultat referenduma je bil 48 %-52 %
        const SHARES: &[&str] =
            &["razmerj", "delitev", "delitv", "delež", "posest", "rezultat", "referendum", "izid", "volit", "mešanic"];
        let shares = ["razmerj", "delitev", "delitv", "deli"].iter().any(|stem| governor.starts_with(stem));
        if let Some(UnitRange { left, right, minus }) =
            t.unit_range(i, &UNITS, " Celzija").filter(|range| !shares && !t.are_shares(i, range, SHARES))
        {
            let case = unit_case(t, &prev);
            // (med 5 °C-10 °C: med petimi stopinjami in desetimi)
            let join = if prev.word == "med" { " in ".to_owned() } else { Link::Dash.join() };
            let words = with_unit(r, &left.0, left.1, case) + &join + minus;
            out.push_str(&(words + &with_unit(r, &right.0, right.1, case)));
            return Some(right.1.1);
        }
        if let Some(range) = t.decimal_range(i) {
            let (words, stop) = decimal_range(r, t, i, &range, &prev);
            out.push_str(&words);
            return Some(stop);
        }
    }

    // A range: 1991–2000, 1991-2000, 2–3 dni, 15.–20. 3., 3.–4. mesto, 15. do
    // 20. marca, 8.30–16.00: "do" between the two, both read alike
    if !in_range {
        let dotted = t.at(end) == b'.' && !t.is_digit(end + 1);
        let left_end = end + usize::from(dotted);
        let mut c = left_end;
        // 10. – 15. maja, 10. - 15. maja, od 1. - 4. razreda (ISSUES.md I-126)
        let sp = t.skip_spaces(c);
        let loose = dotted && ((sp > c && dash_at(t, sp)) || t.is_ascending_range(digits, sp));
        let link = if loose {
            c = t.skip_spaces(sp + if dash_at(t, sp) { 3 } else { 1 });
            Some(Link::Dash)
        } else if dash_at(t, c) {
            c += 3;
            Some(Link::Dash)
        } else if t.at(c) == b'-' && !dotted {
            c += 1;
            Some(Link::Hyphen)
        } else {
            // 15. do 20. marca, 1. in 2. mesto; without the periods only do,
            // and in after med, so that both numbers take the case of the
            // preposition before the first: od 5 do 10 %, od petih do
            // desetih odstotkov; med 5 in 10 °C, med petimi in desetimi
            // stopinjami; od 2 do 3 ur, od dveh do treh ur
            let word = t.next_word(c);
            let joins = if dotted {
                ["do", "in", "ali", "ter", "oziroma"].contains(&word.word)
            } else {
                word.word == "do" || (word.word == "in" && prev.word == "med")
            };
            (word.begin > c && word.lowercase && joins).then(|| {
                c = t.skip_spaces(word.end);
                Link::Word(word.word.to_owned())
            })
        };
        if let Some(link) = link.filter(|_| t.is_digit(c) && t.at(c) != b'0') {
            let right_end = t.digits_end(c);
            let right = t.str(c, right_end);
            let join = link.join();
            // The right side a date: 15.–20. 3. 2026, 15. do 20. marca
            if let Some((date_end, groups)) = t.parse_date(c) {
                out.push_str(&(ordinal(r, digits, "ega") + &join + &r.date_to_words(&groups)));
                return Some(date_end);
            }
            if let Some((words, stop)) = short_date(r, t, c, "ega") {
                out.push_str(&(ordinal(r, digits, "ega") + &join + &words));
                return Some(stop);
            }
            if t.at(right_end) == b'.' {
                // A year before a date is no range: od 2006 do 1. aprila 2007
                if !dotted && !link.is_mark() {
                    return None;
                }
                // The right side an ordinal before a lowercase word (3.–4.
                // mesto); silent_dot_end() would stop at the dash before it
                let noun = counted_word(t, right_end + 1);
                if right_end - c <= 4 && noun.lowercase && !t.is_digit(right_end + 1) {
                    let after = right_end + 1;
                    let ending = if is_month_genitive(noun.word) {
                        "ega"
                    } else {
                        ordinal_ending(&prev.word, noun.word, lowercase_word(&t.next_word(noun.end)))
                    };
                    if ending.is_empty() && loose {
                        return None; // nothing counted: a dash between two sentences
                    }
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
            if dotted {
                return None;
            }
            // Both times: 8.30–16.00
            if t.at(end) == b'.' && two_minutes_after(end) {
                let (mut left, mut right) = (Out::default(), Out::default());
                if let Some(stop) = number_at(r, t, c, &mut right, true)
                    && matches!(number_at(r, t, i, &mut left, true), Some(l) if l == left_end || l == end + 3)
                {
                    out.0.extend(left.0);
                    out.push_str(&join);
                    out.0.extend(right.0);
                    return Some(stop);
                }
            }
            // 500–1.000 ljudi, 500-1.000 ljudi: petsto do tisoč; the loop reads
            // the right number, as every one with its thousands set off (med 500 in 1 000
            // ljudi too; ISSUES.md I-303)
            let grouped =
                matches!(link, Link::Word(_)) && t.thousands_end(c, true).is_some_and(|end| t.at(end) != b'-');
            if grouped || t.thousands_range(digits, end) == Some(c) && t.thousands_end(c, link.is_dash()).is_some() {
                out.push_str(&(range_left(r, digits, "tisoč", &prev.word, "") + &join));
                return Some(c);
            }
            // A hyphen joins a range only between small numbers or two
            // years (2-3 dni, 10-15 %, str. 98-102, 1991-2000); 716-844
            // is a telephone number
            // but 200-250 ml a range (ISSUES.md I-189)
            let short = end - i <= 2 || end - i == 4 && right_end - c == 4;
            let measured = || {
                let name = prev.capital && !t.opens_clause(prev.ahead);
                end - i == 3
                    && !(i > 0 && b"-/+.,)".contains(&t.at(i - 1)))
                    && !TELEPHONE.contains(&prev.word.as_str())
                    && is_counted_range(t, right_end, name)
            };
            // Core i7-8700, Zapisnik 12-2023, postavitev 4-2-3-1, odmerek 1-0-1: no range
            // (ISSUES.md I-280); but [a-z0-9], EF-S10-22mm
            let written_on = || t.after_letter(i) && (digits, right) != ("0", "9");
            let year = || end - i <= 2 && right_end - c == 4 && is_year(right);
            let of_name = || t.is_in_chain(i, right_end) || (written_on() || year()) && !is_measured(t, right_end);
            if matches!(link, Link::Hyphen)
                && (small_value(right) <= value || right_end - c > 4 || !(short || measured()) || of_name())
            {
                return None;
            }
            // Zmagali so 3–1: a result (ISSUES.md I-188); but od 10–5, 22–6 h
            if link.is_dash()
                && end - i <= 2
                && right_end - c <= 2
                && small_value(right) <= value
                && !(t.at(right_end) == b'.' && t.next_word(right_end + 1).lowercase)
                && !["od", "do", "med", "ob", "okoli", "okrog"].contains(&prev.word.as_str())
                && !is_measured_range(t, right_end)
            {
                return None;
            }
            if matches!(t.at(end), b'.' | b',') || t.is_separator_between_digits(right_end) {
                return None;
            }
            if percent_adjective(t, right_end).is_none()
                && let Some((unit, unit_end, scale)) = unit_at(t, right_end)
            {
                // Both numbers in the unit's case: od petih do desetih
                // odstotkov, med petimi in desetimi stopinjami
                let case = unit_case(t, &prev);
                let left_words = count(r, digits, unit, scale, case, true);
                out.push_str(&(left_words + &join + &count(r, right, unit, scale, case, false)));
                return Some(unit_end);
            }
            let mut right_words = r.number_to_words(right);
            // What a single number is written on to (2x, 2-krat, 2-letni)
            // belongs to both: dvakrat do trikrat, dvoletni do triletni
            // (ISSUES.md I-139)
            if let Some((left, _)) = compounded(t, digits, &r.number_to_words(digits), right_end)
                && let Some((right, stop)) = compounded(t, right, &right_words, right_end)
            {
                out.push_str(&(left + &join + &right));
                return Some(stop);
            }
            agree(t, i, right_end, &mut right_words);
            let noun = t.next_word(right_end);
            // (od 1 do 2 TB: the capitals of a unit count; not Aspire E 1-731 G)
            let unit = (noun.word.len() > 1 || noun.word == "W")
                && MASCULINE_UNITS.contains(&noun.word.to_ascii_lowercase().as_str());
            let counted = if unit { noun.word } else { lowercase_word(&noun) };
            let left_words = range_left(r, digits, &right_words, &prev.word, counted);
            out.push_str(&(left_words + &join + &right_words));
            return Some(right_end);
        }
    }

    // Not after another "N." (1. 2. 3.), which would be a list
    let in_list = prev.word.is_empty() && prev.ahead >= 2 && t.at(prev.ahead - 1) == b'.' && t.is_digit(prev.ahead - 2);
    if !in_range
        && !in_list
        && let Some((words, stop)) = short_date(r, t, i, if nominative_date { "i" } else { "ega" })
    {
        out.push_str(&words);
        return Some(stop);
    }

    // Thousands separated by spaces (1 000, 1 000 000, also no-break spaces):
    // one number when the first group has 1 to 3 digits and every other one
    // exactly 3, not after a digit or a plus (+386 41 123 456), not before
    // more digits; a phone number with its leading zero (031 123 456) and
    // single digits (1 2 3) are left as they are, and so is what follows a
    // zero, which begins no such number (0 500)
    if end - i <= 3 && digits != "0" {
        let mut pos = end;
        let mut joined = digits.to_owned();
        let mut group_count = 0;
        while group_count < 8 {
            // (by one blank: with two or a tab it is another item of a screen reader or another
            // cell, stolpec 2   350; ISSUES.md I-268)
            let next = pos + 1;
            if t.at(pos) != b' ' || t.digits_end(next) != next + 3 {
                break;
            }
            joined += t.str(next, next + 3);
            pos = next + 3;
            group_count += 1;
        }
        // Not after a digit, a plus, a bracket or a slash (+386 41 123 456,
        // (031) 731 940, 01/234 567), not after the word telefon or številka,
        // and not after a name inside a sentence (Pentium 2 266 MHz)
        let before_pos = t.blanks_begin(if prev.word.is_empty() { prev.end } else { prev.begin });
        let before = if before_pos > 0 { t.at(before_pos - 1) } else { b' ' };
        // (a digit before the word before is that of another number: Od 5 000 do 10 000
        // evrov, Med 500 in 1 000; ISSUES.md I-303. No telephone number with its country is
        // as short and as round as +10 000 ljudi: +386 112)
        let phone = TELEPHONE.contains(&prev.word.as_str())
            || if prev.word.is_empty() {
                before.is_ascii_digit()
                    || matches!(before, b')' | b'/')
                    || before == b'+' && (joined.len() > 6 || !joined.ends_with("000"))
            } else {
                last_digit(&prev.word).is_ascii_digit()
            };
        let after_name = prev.capital && !t.opens_clause(prev.ahead);
        // MP3 128 kbps: the number of a name glued to its letters is not the
        // first group of a number (the maintainer's report of 2026-11-25)
        // (the right number of a range, 10 000–15 000, is none of these)
        if group_count > 0
            && (t.after_dash(i) || !(phone || after_name || t.after_letter(i)))
            && !t.is_separator_between_digits(pos)
            && t.may_follow_thousands(pos, true, [MASCULINE_UNITS, FEMININE_UNITS])
            && !t.is_colon_in_number(pos)
        {
            if let Some(unit) = unit_at(t, pos) {
                return unit_words(out, &joined, unit);
            }
            if let Some(stop) = t.times_end(pos) {
                out.push_str(&(number_stem(&joined, &r.number_to_words(&joined), true) + "krat"));
                return Some(stop);
            }
            if let Some(right) = t.thousands_range(&joined, pos) {
                out.push_str(&(r.number_to_words(&joined) + &Link::Dash.join()));
                return Some(right);
            }
            let mut words = r.number_to_words(&joined);
            agree(t, i, pos, &mut words);
            out.push_str(&words);
            return Some(pos);
        }
    }

    // Thousands separated by periods (132.457, the shared Slovenian path)
    // before a unit's sign: 1.000 € is tisoč evrov, 2.500 € dva tisoč petsto
    // evrov; and before the dash of a range: 1.000–2.000 ljudi, tisoč do dva
    // tisoč. After a zero the period is the decimal point: 0.005 % was pet
    // odstotkov (ISSUES.md I-135)
    let thousands_after = |pos: usize| t.at(pos) == b'.' && t.digits_end(pos + 1) == pos + 4;
    if end - i <= 3 && digits != "0" && thousands_after(end) {
        let mut pos = end;
        let mut joined = digits.to_owned();
        while thousands_after(pos) {
            joined += t.str(pos + 1, pos + 4);
            pos += 4;
        }
        if t.is_separator_between_digits(pos) {
            return None;
        }
        if let Some(unit) = unit_at(t, pos) {
            return unit_words(out, &joined, unit);
        }
        if let Some(stop) = t.times_end(pos) {
            out.push_str(&(number_stem(&joined, &r.number_to_words(&joined), true) + "krat"));
            return Some(stop);
        }
        let right = t.thousands_range(&joined, pos)?;
        out.push_str(&(r.number_to_words(&joined) + &Link::Dash.join()));
        return Some(right);
    }

    // A number compounded with a word by a hyphen or glued to x: 2-krat
    // dvakrat, 2x dvakrat, 21-krat enaindvajsetkrat, 2-letni dvoletni,
    // 3-letna triletna, 10-letnica desetletnica, 5-dnevni petdnevni, 1-sobno
    // enosobno (SP 2001 dvákrat, dvóléten, desétlétnica), one word so the
    // lexicon's accent applies; not after a letter (A-2), not before a
    // capital (3-D)
    if end - i <= 4
        && (!t.after_letter(i) || t.is_multiplied(i))
        && let Some((words, stop)) = with_ending(r, t, digits, end)
    {
        out.push_str(&words);
        return Some(stop);
    }
    if end - i <= 4
        && (!t.after_letter(i) || t.is_multiplied(i))
        && let Some((words, stop)) = compounded(t, digits, &r.number_to_words(digits), end)
    {
        out.push_str(&words);
        return Some(stop);
    }

    // The hour after ob: ob 5, ob 5h, ob 13 → ob petih, ob trinajstih, when
    // nothing counted follows (SP 2001 pét: priti ob petih |ob 5h|); ob 5
    // urah and ob 5. uri are read by the agreement and the ordinal, and so is
    // ob 5 uri without the period: a singular locative after ob follows no
    // cardinal (ob peti uri, ob deseti minuti; a listener's report of
    // 2026-11-24), while v 1 uri stays v eni uri
    if prev.word == "ob" && end - i <= 2 && (1..=24).contains(&value) {
        let next = t.next_word(end);
        if next.begin > end && next.lowercase && ["uri", "minuti", "sekundi"].contains(&next.word) {
            out.push_str(&ordinal(r, digits, "i"));
            return Some(end);
        }
        #[rustfmt::skip]
        const AFTER_HOUR: &[&str] = &[
            "zjutraj", "zvečer", "dopoldne", "popoldne", "ponoči", "opoldne", "je", "bo", "bomo", "boste",
            "bodo", "se", "sem", "smo", "ste", "pa", "in", "ali", "ter", "do", "na", "v", "pri", "ob",
        ];
        let h_at = |pos: usize| t.at(pos) == b'h' && !t.is_word(pos + 1);
        let mut pos = end;
        let mut hour = false;
        if h_at(pos) {
            hour = true;
            pos += 1;
        } else if !t.is_word(pos) {
            let w = t.skip_spaces(pos);
            if h_at(w) {
                hour = true;
                pos = w + 1;
            } else if matches!(t.at(pos), b'.' | b',' | b':') {
                hour = ends_phrase(t, pos);
            } else {
                let next = t.next_word(pos);
                hour = is_punct_or_end(t, w)
                    || (!next.word.is_empty() && !next.lowercase && !t.is_digit(next.begin))
                    || (next.lowercase && AFTER_HOUR.contains(&next.word));
            }
        }
        if hour {
            out.push_str(hour_locative(value));
            return Some(pos);
        }
    }

    // A decimal with a unit's sign: 1,5 % ena cela pet odstotka, 2,50 € dve
    // celi petdeset evra (the genitive singular after a decimal)
    if matches!(t.at(end), b',' | b'.') && t.is_separator_between_digits(end) {
        let fraction_end = t.digits_end(end + 1);
        if !t.is_separator_between_digits(fraction_end)
            && let Some((unit, unit_end, scale)) = unit_at(t, fraction_end)
        {
            let fraction = t.str(end + 1, fraction_end);
            let words = if t.at(end) == b',' {
                decimal(r, digits, fraction)
            } else {
                let mut whole = r.number_to_words(digits);
                feminine_two(&mut whole); // dve pika pet
                whole + r.separator_words(b'.') + &r.digit_group_to_words(fraction)
            };
            if let Some((word, stop)) = percent_adjective(t, fraction_end) {
                out.push_str(&format!("{words} {word}")); // nič cela devet odstotna
                return Some(stop);
            }
            out.push_str(&format!("{words} {}{scale}", unit.genitive_singular));
            return Some(unit_end);
        }
    }

    // A whole number with a unit's sign: 1 % en odstotek, 2 € dva evra, 5 °C
    // pet stopinj Celzija
    if !t.is_separator_between_digits(end)
        && let Some(unit) = unit_at(t, end)
    {
        return unit_words(out, digits, unit);
    }
    None
}

/// The text with the abbreviation of a century written out in the case of its ordinal: iz
/// 18. st. is iz 18. stoletja, v 11. st. in is v 11. stoletju in (the tester's answer of
/// 2026-12-29; ISSUES.md I-330). Slovenski pravopis 2001 has both abbreviations, st. and
/// stol. The period is silent but where the sentence ends with it. Not the degree of a burn
/// or of a course of study (opekline 2. st., študij 2. st.: stopnje).
pub(crate) fn write_out_centuries(text: &str) -> Cow<'_, str> {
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
        if !["st", "stol", "stolj"].contains(&abbreviation.word) || t.at(end) != b'.' {
            continue;
        }
        let behind = t.skip_spaces(end + 1);
        if t.is_digit(behind) {
            continue;
        }
        let Some(ending) = century_ending(t, start) else { continue };
        out.push_str(t.str(copied, abbreviation.begin));
        if abbreviation.begin == i + 1 {
            out.push(' '); // v 19.st.
        }
        out.push_str("stoletj");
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

/// The ending of *stoletje* for the century whose number stands at `start`, by the words
/// before the first of its numbers (med 15. in 18. st.); nothing where st. is a degree.
fn century_ending(t: Text, start: usize) -> Option<&'static str> {
    const ABBREVIATED: [&str; 3] = ["st", "stol", "stolj"];
    let is_abbreviated = |word: &Prev| ABBREVIATED.contains(&word.word.as_str());
    // The number of an ordinal whose period ends at `end`
    let ordinal_before = |end: usize| {
        let period = end.checked_sub(1).filter(|&at| t.at(at) == b'.')?;
        let digits = (0..period).rev().take_while(|&at| t.is_digit(at)).count();
        (1..=2).contains(&digits).then(|| period - digits)
    };
    let mut first = start;
    loop {
        let word = t.prev_word(first);
        let joint = if ["in", "ali", "ter", "oziroma"].contains(&word.word.as_str()) {
            word.ahead
        } else {
            let mark = t.blanks_begin(first);
            let dash = if t.str(0, mark).ends_with('\u{2013}') { 3 } else { 1 };
            if !(dash == 3 || mark > 0 && matches!(t.at(mark - 1), b'-' | b'/' | b',')) {
                break;
            }
            t.blanks_begin(mark - dash)
        };
        // (med 15. st. in 18. st.)
        let abbreviation = t.prev_word(joint.saturating_sub(1));
        let Some(earlier) = ordinal_before(if is_abbreviated(&abbreviation) { abbreviation.ahead } else { joint })
        else {
            break;
        };
        first = earlier;
    }
    let before = t.prev_word(first);
    let word = before.word.to_lowercase();
    // The degree of a burn, of a course of study
    const DEGREES: [&str; 12] = [
        "opek",
        "ozebl",
        "oparin",
        "hipertenz",
        "študij",
        "študijsk",
        "program",
        "magist",
        "diplom",
        "univ",
        "izobraz",
        "bolon",
    ];
    if t.str(first, start).is_empty() && start + 1 == t.digits_end(start) && t.at(start) <= b'4' {
        let earlier = t.prev_word(before.begin).word.to_lowercase();
        if DEGREES.iter().any(|stem| word.starts_with(stem) || earlier.starts_with(stem)) {
            return None;
        }
    }
    let word = word.as_str();
    if word.is_empty() {
        // v 2. pol. 19. st., zač. 20. st.; the subject at the head of a clause
        let part = before.end.checked_sub(1).filter(|&at| t.at(at) == b'.').map(|at| t.prev_word(at).word);
        let part = part.is_some_and(|part| ["pol", "zač", "sred", "konc", "četrt", "četr"].contains(&part.as_str()));
        return Some(if part { "a" } else { "e" });
    }
    let from = t.prev_word(before.ahead);
    if ["v", "na"].contains(&word)
        && (ordinal_before(before.ahead).is_some() || is_abbreviated(&from) || from.word.starts_with("stoletj"))
    {
        return Some("e"); // iz 19. v 20. st.
    }
    // (v celotnem 19. st., s koncem 19. st.)
    let governor = if word.ends_with("em") { from.word.to_lowercase() } else { String::new() };
    if WITH_LOCATIVE.contains(&word) || WITH_LOCATIVE.contains(&governor.as_str()) || WITH_DATIVE.contains(&word) {
        return Some("u");
    }
    if ["pred", "med", "nad", "pod"].contains(&word) {
        return Some("em");
    }
    #[rustfmt::skip]
    const BEFORE_ACCUSATIVE: &[&str] = &[
        "za", "skozi", "čez", "celo", "vse", "celotno", "to", "prejšnje", "je", "bo", "ni", "in", "ali", "pa", "ter",
        "tudi", "še", "že", "kot", "le", "samo", "šele", "zgodnje", "pozno",
    ];
    Some(if BEFORE_ACCUSATIVE.contains(&word) { "e" } else { "a" })
}
