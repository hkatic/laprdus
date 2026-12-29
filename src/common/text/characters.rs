//! The characters of a host's text as the engine expects them: a letter in one
//! piece, and nothing that cannot be seen inside a word.

use std::borrow::Cow;

/// A combining mark, the letters it stands on and what they are together: the
/// letters the languages have, those of `frontend::letters::foreign()` and the
/// vowels with an accent. The accent marks of the dictionaries that are not in
/// this table (double grave, inverted breve, macron) are read by the tokenizer
/// from the mark itself.
const COMPOSED: [(char, &str, &str); 14] = [
    ('\u{300}', "aeiouAEIOU", "àèìòùÀÈÌÒÙ"),
    ('\u{301}', "aceilnorsuyzACEILNORSUYZгкГК", "áćéíĺńóŕśúýźÁĆÉÍĹŃÓŔŚÚÝŹѓќЃЌ"),
    ('\u{302}', "aeioucgsAEIOUCGS", "âêîôûĉĝŝÂÊÎÔÛĈĜŜ"),
    ('\u{303}', "anoiuANOIU", "ãñõĩũÃÑÕĨŨ"),
    ('\u{306}', "aegiouAEGIOUиИуУ", "ăĕğĭŏŭĂĔĞĬŎŬйЙўЎ"),
    ('\u{307}', "cegzCEGIZ", "ċėġżĊĖĠİŻ"),
    ('\u{308}', "aeiouyAEIOUYеЕіІ", "äëïöüÿÄËÏÖÜŸёЁїЇ"),
    ('\u{30A}', "auAU", "åůÅŮ"),
    ('\u{30B}', "ouOU", "őűŐŰ"),
    ('\u{30C}', "cdelnrstzgCDELNRSTZG", "čďěľňřšťžǧČĎĚĽŇŘŠŤŽǦ"),
    ('\u{31B}', "ouOU", "ơưƠƯ"),
    ('\u{326}', "stST", "șțȘȚ"),
    ('\u{327}', "cgklnstCGKLNST", "çģķļņşţÇĢĶĻŅŞŢ"),
    ('\u{328}', "aeiuAEIU", "ąęįųĄĘĮŲ"),
];

/// The letter `base` and the combining mark `mark` are together.
fn composed(base: char, mark: char) -> Option<char> {
    let &(_, bases, letters) = COMPOSED.iter().find(|&&(known, ..)| known == mark)?;
    letters.chars().nth(bases.chars().position(|known| known == base)?)
}

fn is_combining(c: char) -> bool {
    matches!(c, '\u{300}'..='\u{36F}')
}

/// The characters that show nothing: the soft hyphen, the zero-width space,
/// joiners and marks, those that set the direction of the text (around a
/// telephone number of an iPhone's contacts) and the byte order mark.
fn is_invisible(c: char) -> bool {
    matches!(
        c,
        '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{202A}'..='\u{202E}' | '\u{2060}'..='\u{2064}'
            | '\u{2066}'..='\u{2069}' | '\u{FEFF}'
    )
}

/// Letters written as a base letter and a combining mark in one piece: the
/// file names of a Mac and the text of many PDF files are written so. "c" and
/// a caron were *ce* and the rest of the word a word of its own, and "c" and
/// an acute a c with an accent (ISSUES.md I-129).
pub fn compose(text: &str) -> Cow<'_, str> {
    if !text.contains(is_combining) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match out.chars().last().filter(|_| is_combining(c)).and_then(|base| composed(base, c)) {
            Some(letter) => {
                out.pop();
                out.push(letter);
            }
            None => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// The ligatures of printers as their letters: the text of many PDF files has them, and
/// *proﬁl* was *prol* (ISSUES.md I-271).
fn without_ligatures(text: &str) -> Cow<'_, str> {
    const LIGATURES: [(char, &str); 7] =
        [('ﬀ', "ff"), ('ﬁ', "fi"), ('ﬂ', "fl"), ('ﬃ', "ffi"), ('ﬄ', "ffl"), ('ﬅ', "st"), ('ﬆ', "st")];
    if !text.contains(|c| ('ﬀ'..='ﬆ').contains(&c)) {
        return Cow::Borrowed(text);
    }
    let mut out = String::with_capacity(text.len());
    for c in text.chars() {
        match LIGATURES.iter().find(|&&(ligature, _)| ligature == c) {
            Some((_, letters)) => out.push_str(letters),
            None => out.push(c),
        }
    }
    Cow::Owned(out)
}

/// [`compose`], and the text without the characters nobody sees. A web page's
/// soft hyphens made four words of *razumijevanje*, each with a stress of its
/// own (ISSUES.md I-128); version 1.0 passed over them. Two are kept where
/// they say something: the zero-width joiner between two emoji, which is a part
/// of the emoji, and a zero-width space behind a punctuation mark, where a
/// clause ends as it does before a blank.
pub fn normalize(text: &str) -> Cow<'_, str> {
    if let Cow::Owned(letters) = without_ligatures(text) {
        return Cow::Owned(normalize(&letters).into_owned());
    }
    if !text.contains(is_invisible) {
        return compose(text);
    }
    let mut out = String::with_capacity(text.len());
    let mut rest = text.chars();
    while let Some(c) = rest.next() {
        let speaks = |c: Option<char>| c.is_some_and(char::is_alphanumeric);
        let keep = match c {
            '\u{200D}' => !speaks(out.chars().last()) && !speaks(rest.clone().next()),
            '\u{200B}' => out.ends_with(|c: char| c.is_ascii_punctuation()) && speaks(rest.clone().next()),
            _ => !is_invisible(c),
        };
        if keep {
            out.push(c);
        }
    }
    Cow::Owned(compose(&out).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_has_a_letter_for_every_letter() {
        for (mark, bases, letters) in COMPOSED {
            assert_eq!(bases.chars().count(), letters.chars().count(), "U+{:04X}", u32::from(mark));
            // The same case on both sides
            for (base, letter) in bases.chars().zip(letters.chars()) {
                assert_eq!(base.is_uppercase(), letter.is_uppercase(), "{base} {letter}");
            }
        }
    }

    #[test]
    fn a_letter_and_its_mark_are_one_letter() {
        for (text, expected) in [
            ("c\u{30C}as\u{30C}a", "čaša"),
            ("Z\u{30C}ivot kuc\u{301}a", "Život kuća"),
            ("Erdog\u{306}an, S\u{327}ahin", "Erdoğan, Şahin"),
            ("tele\u{300}fon", "telèfon"),
            ("Чаи\u{306}ковскии\u{306}", "Чайковский"),
            // No letter of the table: the tokenizer reads the mark
            ("ko\u{30F}ntrola q\u{30C}", "ko\u{30F}ntrola q\u{30C}"),
            ("\u{30C}a", "\u{30C}a"),
        ] {
            assert_eq!(compose(text), expected);
            assert_eq!(normalize(text), expected);
        }
        assert!(matches!(normalize("Dobar dan, čaša 😀"), Cow::Borrowed(_)));
    }

    #[test]
    fn what_cannot_be_seen_is_not_there() {
        for (text, expected) in [
            ("raz\u{AD}u\u{AD}mije\u{AD}vanje", "razumijevanje"),
            ("knji\u{200B}ga knji\u{200D}ga knji\u{2060}ga", "knjiga knjiga knjiga"),
            ("\u{202A}+385 91 234 5678\u{202C}", "+385 91 234 5678"),
            ("u \u{200B}5 sati", "u 5 sati"),
            ("\u{FEFF}Dobar dan\u{200E}.", "Dobar dan."),
            ("c\u{AD}\u{30C}a", "ča"),
            ("ﬁnancije, proﬁl, kon\u{AD}ﬂikt, eﬃ", "financije, profil, konflikt, effi"),
            // A clause ends here, as before a blank
            ("Pažnja!\u{200B}Novo", "Pažnja!\u{200B}Novo"),
            // An emoji of several, and one without joiners
            ("👩\u{200D}💻 👁\u{FE0F}\u{200D}🗨", "👩\u{200D}💻 👁\u{FE0F}\u{200D}🗨"),
        ] {
            assert_eq!(normalize(text), expected, "{text:?}");
        }
    }
}
