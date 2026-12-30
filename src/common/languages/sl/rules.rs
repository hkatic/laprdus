//! Slovenian, as the engine asks for it: the front end with the user's
//! accent entries, the number words and the hooks of the number converter.

use super::frontend::{self, Slovenian as Words};
use super::{abbreviations, marks, numerals, rulers, words, written_out};
use crate::languages::{LanguageFrontend, Rules};
use crate::prosody::Utterance;
use crate::text::Punctuation;
use crate::text::clauses::Clause;
use crate::text::frontend::{LanguageWords, UserLexicon};
use crate::text::numbers::cardinal::{Numerals, SOUTH_SLAVIC_SCALES, ScaleAgreement};
use crate::text::numbers::roman::{self, Centuries, Romans};
use crate::text::numbers::scan::{Link, Out, Text, Unit, join_parts};
use crate::text::numbers::signs::SignWords;
use crate::text::numbers::spacing::RangeWords;
use crate::text::numbers::{Grammar, NumberReader, PriceRange};
use std::borrow::Cow;
use std::sync::Arc;

/// Slovenian, as the engine asks for it.
pub struct Slovenian;

impl Rules for Slovenian {
    fn frontend(&self) -> Box<dyn LanguageFrontend> {
        Box::new(Frontend { user: None })
    }

    fn words(&self) -> &'static dyn LanguageWords {
        &Words
    }

    fn numbers(&self) -> &'static dyn Grammar {
        &Numbers
    }

    fn spelled_name(&self, character: &str) -> Option<&'static str> {
        words::spelled_name(character)
    }

    fn spelled_by_sound(&self, letter: &[char]) -> Option<&'static str> {
        words::spelled_by_sound(letter)
    }

    fn mark_clauses(&self, clauses: &mut [Clause]) {
        abbreviations::mark_clauses(clauses);
        marks::mark_clauses(clauses);
    }

    fn check_verb_entry(&self, _entry: &[char]) -> Result<(), &'static str> {
        Err("Slovenian has word entries only")
    }
}

/// The Slovenian front end with the user's accent lexicon.
struct Frontend {
    /// The user's lexicon as given, for its Slovenian entries.
    user: Option<Arc<UserLexicon>>,
}

impl LanguageFrontend for Frontend {
    fn set_user_lexicon(&mut self, lexicon: Option<Arc<UserLexicon>>) {
        self.user = lexicon;
    }
}

impl crate::text::Frontend for Frontend {
    fn read(&self, text: &[char], punct: Punctuation, letter_sounds: bool, word_pauses: bool) -> Utterance {
        // The user's entries for Slovenian, when there are any
        let user = self.user.as_deref().map(|user| &user.slovenian).filter(|lexicon| !lexicon.is_empty());
        frontend::process(text, punct, letter_sounds, word_pauses, user)
    }

    fn letter_sound(&self, letter: &[char]) -> Utterance {
        frontend::letter_sound(letter)
    }
}

/// The Slovenian number words (Slovenski pravopis 2001, § 11 and § 536):
/// nič, ena, dve, tri, štiri, pet, šest, sedem, osem, devet; enajst, dvajset;
/// the ones before the tens as one word (enaindvajset, štiriinštirideset);
/// dvesto, štiristo; the invariable tisoč (dva tisoč, pet tisoč, tristo en
/// tisoč); milijon with the dual (dva milijona), nominative plural (trije
/// milijoni, štirje milijoni) and genitive plural (pet milijonov,
/// enaindvajset milijonov); milijarda, dve milijardi, tri milijarde, pet
/// milijard.
static NUMERALS: Numerals = Numerals {
    // The word of a digit inside a longer number: dva tisoč, sto dva. The
    // number 2 itself is dve. en/ena and dva/dve agree with a scale word, and
    // the compounds have dva- (dvaindvajset)
    digits: ["nič", "ena", "dva", "tri", "štiri", "pet", "šest", "sedem", "osem", "devet"],
    // SP 2001, § 11 and SSKJ² give dve as the name of the number 2 (ena in
    // ena je dve), also in a phone number (Jezikovna svetovalnica, "Uporaba
    // dva in dve", 2014)
    two_alone: "dve",
    teens: [
        "",
        "enajst",
        "dvanajst",
        "trinajst",
        "štirinajst",
        "petnajst",
        "šestnajst",
        "sedemnajst",
        "osemnajst",
        "devetnajst",
    ],
    tens: [
        "",
        "deset",
        "dvajset",
        "trideset",
        "štirideset",
        "petdeset",
        "šestdeset",
        "sedemdeset",
        "osemdeset",
        "devetdeset",
    ],
    hundreds: ["", "sto", "dvesto", "tristo", "štiristo", "petsto", "šeststo", "sedemsto", "osemsto", "devetsto"],
    // tisoč does not change: tisoč, dva tisoč, pet tisoč
    thousand: ["tisoč"; 4],
    // en milijon, dva milijona (dual), trije/štirje milijoni, pet milijonov,
    // and the genitive plural of every compound (enaindvajset milijonov)
    million: ["lijon", "lijona", "lijoni", "lijonov"],
    // ena milijarda, dve milijardi (dual), tri/štiri milijarde, pet milijard
    milliard: ["lijarda", "lijardi", "lijarde", "lijard"],
    scales: SOUTH_SLAVIC_SCALES,
    feminine_thousand: false,
    // The unit of a compound numeral: enaindvajset, dvaindvajset,
    // triindvajset, štiriindvajset ... (Slovenski pravopis 2001, § 536)
    ones_first: true,
    plural_after_compound_one: false,
    // One to four agree with the scale word: en tisoč, dva tisoč, tri tisoč,
    // štiri tisoč; en milijon, dva milijona, trije milijoni, štirje
    // milijoni; ena milijarda, dve milijardi, tri milijarde, štiri milijarde
    scale_agreement: ScaleAgreement::UpToFour([
        ["en", "en", "ena"],
        ["dva", "dva", "dve"],
        ["tri", "trije", "tri"],
        ["štiri", "štirje", "štiri"],
    ]),
};

/// How Slovenian reads numbers, as the number converter asks.
struct Numbers;

fn is_century_noun(word: &str) -> bool {
    word.starts_with("stoletj")
}

/// The centuries in Roman numerals, which have their period: v XIX. stoletju, but V
/// stoletju is the preposition.
const CENTURIES: Centuries = Centuries {
    is_noun: is_century_noun,
    abbreviations: &["st", "stol", "stolj"],
    joining: &["in", "ali", "ter", "do", "oziroma", "pa"],
    passage: [&["iz", "z", "s", "od"], &["v", "na"]],
    without_period: false,
};

/// The words that begin a sentence before VI the pronoun and IV intravenous, and name nothing
/// that is numbered: Kako VI, Terapija IV (ISSUES.md I-224, I-228).
#[rustfmt::skip]
const NO_NAMES: &[&str] = &[
    "kaj", "kako", "kdaj", "kdor", "kdo", "kje", "kam", "ko", "če", "ker", "da", "ali", "in", "a", "pa",
    "ampak", "toda", "samo", "zdaj", "danes", "jutri", "včeraj", "potem", "morda", "prosim", "torej", "tukaj",
    "tu", "to", "tudi", "ste", "hvala", "saj", "kot", "koga", "komu", "kateri", "terapija", "infuzija",
    "injekcija", "uporaba", "zdravilo", "antibiotik", "odmerek", "kanila", "raztopina", "dajanje", "pristop",
];

/// The other Roman numerals. An ordinal has its period (Slovenski pravopis 2001: Aleksander
/// I., II. svetovna vojna), so one without it is a number: Clio II.
const ROMANS: Romans = Romans {
    joining: &["in", "ali", "ter", "do", "oziroma"],
    ordinal_without_period: false,
    is_part: |word| {
        const STEMS: [&str; 10] =
            ["poglavj", "podpoglavj", "razdel", "odstav", "člen", "knjig", "zvez", "stopnj", "kategorij", "stadij"];
        ["del", "dela", "delu", "tip", "tipa", "faza", "faze"].contains(&word)
            || STEMS.iter().any(|stem| word.starts_with(stem))
    },
    is_named: |word| {
        // (IV behind any other word is intravenous: daje se IV)
        const STEMS: [&str; 8] = ["skupin", "razred", "prilog", "točk", "tabel", "letnik", "sklop", "šol"];
        ["slika", "slike", "sliki", "del", "delu", "golf", "golfa", "golfu", "golfom", "clio", "clia", "cliu", "cliom"]
            .contains(&word)
            || STEMS.iter().any(|stem| word.starts_with(stem))
    },
    word: "V",
    headings: &["poglavje", "podpoglavje", "razdelek", "člen", "del"],
    persons: &[],
    is_ranked: |word| {
        const STEMS: [&str; 12] = [
            "četrtletj",
            "semest",
            "dinastij",
            "armad",
            "generacij",
            "olimpij",
            "zasedanj",
            "izdaj",
            "konferenc",
            "festival",
            "poglavj",
            "stadij",
        ];
        ["leto", "leta", "letu", "letnik", "letnika", "letniku", "skupina", "skupine", "skupini", "skupino"]
            .contains(&word)
            || STEMS.iter().any(|stem| word.starts_with(stem))
            || is_century_noun(word)
    },
    no_names: NO_NAMES,
    governs: numerals::is_preposition,
    numbered: &[
        "gimnazij",
        "razred",
        "osnovn",
        "lig",
        "svetovn",
        "nadstropj",
        "stopnj",
        "kategorij",
        "kongres",
        "brigad",
        "faz",
        "simfonij",
        "slovensk",
        "mednarodn",
    ],
    capital_adjectives: &["svetovn", "vatikansk", "lateransk", "balkansk", "punsk"],
    ruler: rulers::ruler,
    title: rulers::title,
    everyday: rulers::EVERYDAY,
    byname: rulers::byname,
    is_royal: rulers::is_royal,
    is_century: is_century_noun,
    years: &["leta", "letu", "leto"],
    dynasties: rulers::DYNASTIES,
    written_endings: &["i", "a", "o", "ega", "emu", "em", "im", "ih", "e"],
    ordinal: numerals::ordinal,
};

impl Grammar for Numbers {
    fn numerals(&self) -> &'static Numerals {
        &NUMERALS
    }

    fn write_out<'a>(&self, r: &NumberReader, text: &'a str) -> Cow<'a, str> {
        let written = written_out::write_out(text);
        let text = match roman::centuries(&written, &CENTURIES) {
            Cow::Owned(changed) => Cow::Owned(changed),
            Cow::Borrowed(_) => written,
        };
        let text = match roman::numerals(r, &text, &ROMANS) {
            Cow::Owned(changed) => Cow::Owned(changed),
            Cow::Borrowed(_) => text,
        };
        match numerals::write_out_centuries(&text) {
            Cow::Owned(changed) => Cow::Owned(changed),
            Cow::Borrowed(_) => text,
        }
    }

    fn sign_words(&self) -> Option<&'static SignWords> {
        Some(&numerals::SIGNS)
    }

    fn range_words(&self) -> Option<&'static RangeWords> {
        Some(&numerals::RANGES)
    }

    fn units(&self) -> &'static [Unit; 4] {
        &numerals::UNITS
    }

    fn home_country(&self) -> &'static str {
        "386"
    }

    /// The decimal comma read by name, where the number is not read as a
    /// decimal (tri cele štirinajst).
    fn decimal_comma(&self) -> &'static str {
        " vejica "
    }

    fn number_at(&self, r: &NumberReader, t: Text, i: usize, out: &mut Out) -> Option<usize> {
        numerals::number_at(r, t, i, out, false)
    }

    fn agree(&self, t: Text, start: usize, end: usize, words: &mut String) {
        numerals::agree(t, start, end, words);
    }

    fn ordinal_before(&self, r: &NumberReader, t: Text, start: usize, end: usize, after: usize) -> String {
        numerals::ordinal_before(r, t, start, end, after)
    }

    /// Slovenian reads a date in the genitive, which does not depend on the
    /// sentence: sedmega desetega dva tisoč šestindvajset (Jezikovna
    /// svetovalnica, ZRC SAZU: "šestega julija dva tisoč deset").
    fn date_to_words(&self, r: &NumberReader, groups: &[&str; 3]) -> String {
        join_parts([
            numerals::ordinal(r, groups[0], "ega"),
            numerals::ordinal(r, groups[1], "ega"),
            r.number_to_words(groups[2]),
        ])
    }

    /// The hour and the minute: dve trideset.
    fn clock_part(&self, part: &mut String) {
        numerals::feminine_two(part);
    }

    /// 132.457 is sto dvaintrideset tisoč štiristo sedeminpetdeset
    /// (Slovenski pravopis 2001, § 253).
    fn groups_thousands_by_period(&self) -> bool {
        true
    }

    /// tri cele štirinajst.
    fn names_decimals(&self) -> bool {
        true
    }

    fn is_command(&self, t: Text, start: usize, next: usize) -> bool {
        // (v 1. ustavi: behind a preposition the noun)
        t.digits_end(start) - start <= 2
            && !numerals::is_preposition(&t.prev_word(start).word)
            && numerals::is_command(t.next_word(next).word)
    }

    /// pet do deset evrov, ena cela pet do dva evra; do petih do desetih evrov.
    fn currency_range(&self, r: &NumberReader, t: Text, start: usize, range: &PriceRange) -> Option<String> {
        let case = numerals::unit_case(t, &t.prev_word(start));
        let left = match range.left {
            (whole, Some(fraction)) => numerals::decimal(r, whole, fraction),
            (whole, None) => numerals::count(r, whole, range.unit, "", case, true),
        };
        let right = match range.right {
            (whole, Some(fraction)) => {
                format!("{} {}", numerals::decimal(r, whole, fraction), range.unit.genitive_singular)
            }
            (whole, None) => numerals::count(r, whole, range.unit, "", case, false),
        };
        Some(left + &Link::Dash.join() + &right)
    }

    fn currency_amount(&self, r: &NumberReader, t: Text, start: usize, whole: &str, unit: &Unit) -> String {
        let case = numerals::unit_case(t, &t.prev_word(start));
        numerals::count(r, whole, unit, "", case, false)
    }

    fn decimal(&self, r: &NumberReader, whole: &str, fraction: &str) -> String {
        numerals::decimal(r, whole, fraction)
    }
}
