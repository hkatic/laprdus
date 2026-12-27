//! The words of English that have a weak form: said without stress and with
//! a reduced vowel unless something makes them strong.
//!
//! Sources, named in `docs/english.md` ("Weak forms"):
//!
//! - Australian: Mannell and Cox, "Phonemic (broad) transcription of
//!   Australian English" (Macquarie University), the table of function
//!   words: citation form, form in connected speech, form in rapid speech.
//!   Where it stars the citation form as common in connected speech too
//!   (been, do, does, he, her, him, his, is, must, some, that, there, were,
//!   who, will, would, you), the full vowel is kept here, without stress.
//! - British: J. C. Wells's blog "strong and weak" (March 2011: at, them,
//!   from, us, are, for; on always strong) and the transcribed passage of
//!   Roach 2004 (JIPA 34(2), p. 244: the, and, was, were, that, than, as, of,
//!   at, to, he, his).
//! - American: the reduced variants CMUdict lists beside the full ones (to,
//!   the, a, and, can, for, was, of, from, at, as, them, than, that, have,
//!   has, had, are, were). No list from a description of General American
//!   was read; the conditions below are applied to all three accents.
//! - When the strong form is said: at the end of a sentence, in a contrast,
//!   in a coordination, under emphasis, when the word is cited (a summary of
//!   Roach, English Phonetics and Phonology, ch. 12; the chapter itself was
//!   not read). Here: a preposition or an auxiliary verb is strong at the end
//!   of its clause and before a pause; an article, a conjunction and a
//!   pronoun stay weak there (tell them, I saw her), which is a choice of
//!   this implementation.
//!
//! The forms are in the notation of `dia.rs`; `r` is written wherever a
//! rhotic accent says it, so that for is [fɚ] in American English and [fə],
//! with a linking r before a vowel, in the others.

/// What kind of word a function word is: it decides where the word is strong.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Kind {
    Article,
    Preposition,
    Conjunction,
    Auxiliary,
    Pronoun,
    /// A determiner or adverb that only loses its accent (this, some, not
    /// ...): its vowel stays.
    Other,
}

/// A function word.
#[derive(Clone, Copy, Debug)]
pub(super) struct Function {
    pub word: &'static str,
    pub kind: Kind,
    /// The form without stress, before a consonant.
    pub weak: &'static str,
    /// ... before a vowel, where it differs (the, to, and); else empty.
    pub weak_before_vowel: &'static str,
    /// The form with stress; `U:` and `GA:` begin an accent's own, as in the
    /// lexicon.
    pub strong: &'static str,
}

const fn word(word: &'static str, kind: Kind, weak: &'static str, strong: &'static str) -> Function {
    Function { word, kind, weak, weak_before_vowel: "", strong }
}

use Kind::{Article, Auxiliary, Conjunction, Other, Preposition, Pronoun};

/// Sorted by word.
static WORDS: &[Function] = &[
    word("a", Article, "@", "'e"),
    word("am", Auxiliary, "@m", "'am"),
    word("an", Article, "@n", "'an"),
    Function { word: "and", kind: Conjunction, weak: "@n", weak_before_vowel: "@nd", strong: "'and" },
    word("are", Auxiliary, "@r", "'Ar"),
    word("as", Conjunction, "@z", "'az"),
    word("at", Preposition, "@t", "'at"),
    word("be", Auxiliary, "by", "b'i"),
    word("been", Auxiliary, "bIn", "U:b'In|GA:b'in"),
    word("but", Conjunction, "b@t", "b'Vt"),
    word("by", Preposition, "bY", "b'Y"),
    word("can", Auxiliary, "k@n", "k'an"),
    word("could", Auxiliary, "kUd", "k'Ud"),
    word("did", Auxiliary, "dId", "d'Id"),
    word("do", Auxiliary, "du", "d'u"),
    word("does", Auxiliary, "dVz", "d'Vz"),
    word("for", Preposition, "f@r", "f'Or"),
    word("from", Preposition, "fr@m", "U:fr'Vm|GA:fr'Qm"),
    word("had", Auxiliary, "h@d", "h'ad"),
    word("has", Auxiliary, "h@z", "h'az"),
    word("have", Auxiliary, "h@v", "h'av"),
    word("he", Pronoun, "hy", "h'i"),
    word("her", Pronoun, "h@r", "h'3r"),
    word("him", Pronoun, "hIm", "h'Im"),
    word("his", Pronoun, "hIz", "h'Iz"),
    word("i", Pronoun, "Y", "'Y"),
    word("if", Conjunction, "If", "'If"),
    word("in", Preposition, "In", "'In"),
    word("into", Preposition, "Int@", "'Intu"),
    word("is", Auxiliary, "Iz", "'Iz"),
    word("it", Pronoun, "It", "'It"),
    word("its", Pronoun, "Its", "'Its"),
    word("me", Pronoun, "my", "m'i"),
    word("must", Auxiliary, "mVst", "m'Vst"),
    word("my", Pronoun, "mY", "m'Y"),
    word("of", Preposition, "@v", "U:'Vv|GA:'Qv"),
    // "on, always ɒn" (Wells): the vowel stays
    word("on", Preposition, "Qn", "'Qn"),
    word("or", Conjunction, "Or", "'Or"),
    word("our", Pronoun, "Wr", "'Wr"),
    word("shall", Auxiliary, "S@l", "S'al"),
    word("she", Pronoun, "Sy", "S'i"),
    word("should", Auxiliary, "SUd", "S'Ud"),
    word("so", Conjunction, "so", "s'o"),
    word("some", Other, "sVm", "s'Vm"),
    word("than", Conjunction, "D@n", "D'an"),
    word("that", Conjunction, "D@t", "D'at"),
    Function { word: "the", kind: Article, weak: "D@", weak_before_vowel: "Dy", strong: "D'i" },
    word("their", Pronoun, "D8r", "D'8r"),
    word("them", Pronoun, "D@m", "D'Em"),
    word("there", Other, "D@r", "D'8r"),
    word("they", Pronoun, "De", "D'e"),
    word("this", Other, "DIs", "D'Is"),
    Function { word: "to", kind: Preposition, weak: "t@", weak_before_vowel: "tu", strong: "t'u" },
    word("us", Pronoun, "@s", "'Vs"),
    word("was", Auxiliary, "w@z", "w'Qz"),
    word("we", Pronoun, "wy", "w'i"),
    word("were", Auxiliary, "w@r", "w'3r"),
    word("will", Auxiliary, "wIl", "w'Il"),
    word("with", Preposition, "wID", "w'ID"),
    word("would", Auxiliary, "wUd", "w'Ud"),
    word("you", Pronoun, "ju", "j'u"),
    word("your", Pronoun, "j@r", "j'Or"),
];

/// The function word a word is, written in small letters.
pub(super) fn find(word: &str) -> Option<&'static Function> {
    WORDS.binary_search_by(|entry| entry.word.cmp(word)).ok().map(|i| &WORDS[i])
}

/// Words that open a clause the verb *have* and *that* do not belong to as
/// helpers: after *have*, *has*, *had* one of these means the verb is the
/// main verb (I have a car, she has no time), which keeps its vowel.
pub(super) fn begins_noun_phrase(word: &str) -> bool {
    matches!(
        word,
        "a" | "an"
            | "the"
            | "my"
            | "your"
            | "his"
            | "her"
            | "its"
            | "our"
            | "their"
            | "no"
            | "some"
            | "any"
            | "this"
            | "that"
            | "these"
            | "those"
            | "to"
            | "it"
            | "one"
            | "two"
            | "three"
            | "many"
            | "much"
            | "more"
            | "enough"
    )
}

/// A subject pronoun: after *that*, it shows the conjunction (I know that he
/// came), which is weak, and not the demonstrative (that man), which is not.
pub(super) fn is_subject(word: &str) -> bool {
    matches!(word, "i" | "you" | "he" | "she" | "we" | "they" | "it" | "there" | "the" | "a" | "an" | "this" | "these")
}

/// A form of *be* or a modal after *there*: the existential *there* (there is
/// a book), weak; the adverb of place (over there) is not.
pub(super) fn follows_existential_there(word: &str) -> bool {
    matches!(
        word,
        "is" | "are"
            | "was"
            | "were"
            | "will"
            | "would"
            | "has"
            | "have"
            | "had"
            | "can"
            | "could"
            | "may"
            | "might"
            | "must"
            | "should"
            | "isn't"
            | "aren't"
            | "wasn't"
            | "weren't"
            | "won't"
            | "be"
            | "been"
            | "seems"
    ) || word == "'s"
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::languages::en::dia;

    #[test]
    fn the_table_is_sorted_and_its_forms_are_forms() {
        assert!(WORDS.windows(2).all(|pair| pair[0].word < pair[1].word));
        for entry in WORDS {
            for form in [entry.weak, entry.weak_before_vowel].into_iter().filter(|form| !form.is_empty()) {
                assert!(dia::is_form(form) && !form.contains('\''), "{}: {form}", entry.word);
            }
            for form in entry.strong.split('|') {
                let form = form.split_once(':').map_or(form, |(_, form)| form);
                assert!(dia::is_form(form) && form.contains('\''), "{}: {form}", entry.word);
            }
        }
        assert_eq!(find("the").map(|entry| entry.weak_before_vowel), Some("Dy"));
        assert!(find("cat").is_none());
    }
}
