//! Marks the number converter leaves in the text for the front end and the
//! synthesizers.
//!
//! All are Unicode noncharacters (U+FDD0..U+FDEF are set aside for a
//! program's internal use and are not interchanged), so no text a host sends
//! has them: a private use character can come from an icon font in the label
//! of a button. They sit between two spaces or after a word, and the clause
//! splitter passes them on as it does any letter.
//!
//! The marks here count up from U+FDD0. U+FDE8 to U+FDEF are the marks of a
//! Slovenian clause (`languages/sl/marks.rs`): a new mark takes neither.
//! U+FDE0 is Spanish's (`languages/es/text.rs`).

/// A short pause inside a clause, before the next word: between the hours,
/// minutes and seconds of a clock time (12:30:45) and between the day, month
/// and year of a numeric date (10.11.2026.). The melody of the sentence goes
/// on over it; a comma would end the clause there ("u dvanaest, trideset u
/// uredu"). Written as a word of its own, `" <mark> "`.
pub const MINOR_BREAK_MARK: char = '\u{FDD0}';

/// Directly after the letters of a designation written with capital letters
/// glued to a number (A17, F5, S22, AB12): they are letters, read by their
/// names or sounds as the spelling mode says, never the words they are
/// spelled like (the conjunctions a and i, the prepositions u, o, s and k,
/// the words na, do, on). The languages also mark with it DNA and STA, where
/// they are the acid and the news agency and not the words dna and sta (`abbreviations.rs`
/// of `languages/hr`, `sr`, `bs` and `sl`).
pub const LETTER_CODE_MARK: char = '\u{FDD1}';

/// A pause between two items a screen reader says in one breath, before the
/// next word: the contents of a spreadsheet cell and its address (Marjan
/// A17), an address and the number after it (A20 5). As
/// [`MINOR_BREAK_MARK`] in every way but its length, the user's whole comma
/// pause: half of it, 54 ms at a screen reader's settings, was not heard as a
/// pause between the two (a listener's report through NVDA in Excel,
/// November 2026).
pub const ITEM_BREAK_MARK: char = '\u{FDD2}';

/// Before a word: the word the sentence is about, which carries its main
/// accent whatever its place (I *asked* for the red one). The engine writes
/// it for an emphasis it was given in an English text (SSML's `<emphasis>`,
/// SAPI's `<emph>`, a voice tag); a language whose melody has no such accent
/// passes it over. Capital letters never mean it.
pub const FOCUS_MARK: char = '\u{FDD3}';

/// `text` with [`FOCUS_MARK`] before each of its words: a stretch that is
/// emphasized. A word begins at a letter or a figure after a blank or at the
/// head of the text; what is there already is kept as it is.
pub fn mark_focus(text: &str) -> String {
    mark_focus_after(text, false)
}

/// The same for a text that may go on with a word begun before it
/// (`un<emphasis>read</emphasis>`), whose rest is no word to mark.
pub fn mark_focus_after(text: &str, in_word: bool) -> String {
    let mut out = String::with_capacity(text.len() + 8);
    let mut at_head = !in_word;
    for c in text.chars() {
        if at_head && c.is_alphanumeric() {
            out.push(FOCUS_MARK);
        }
        at_head = c.is_whitespace();
        out.push(c);
    }
    out
}

/// After the words of a clause, followed by one letter: the tune of the
/// clause where `Rules::mark_clauses()`, which sees the clauses around it,
/// knows more than the clause shows (an item of a list, a name called after
/// a sentence). The language that writes it defines the letters and reads
/// them in its own front end.
pub const TUNE_MARK: char = '\u{FDD4}';

/// A change of the way the text is spoken, before the next word: the rate,
/// the pitch, the volume, the emphasis ... that SSML or a voice tag gives a
/// part of a text (`crate::markup`). The engine writes one, as a word of its
/// own, wherever a part begins, and the n-th mark of a text begins its n-th
/// style. The sentence stays whole, so every word is read in its context (the
/// preposition of "s <emphasis>Petrom</emphasis>" is no lone letter); the
/// synthesizers render the parts one after another. Only a text with markup
/// has them.
pub const STYLE_MARK: char = '\u{FDD5}';

/// How many changes of style a text has.
pub fn style_changes(text: &[char]) -> usize {
    text.iter().filter(|&&c| c == STYLE_MARK).count()
}
