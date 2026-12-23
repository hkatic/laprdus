//! Emoji dictionary: emoji replaced by their names ("😀" → "nasmijano lice").

use super::{Kind, entries, pairs, read};
use std::collections::HashMap;
use std::path::Path;

/// Longest emoji sequence looked for (bytes of UTF-8); complex ZWJ sequences
/// span 25 and more.
const MAX_EMOJI_BYTES: usize = 32;

/// An emoji without its variation selectors (U+FE0F emoji presentation,
/// U+FE0E text presentation): ❤️ and ❤ are the same entry.
fn without_variation_selectors(emoji: &str) -> String {
    emoji.chars().filter(|c| !matches!(c, '\u{FE0E}' | '\u{FE0F}')).collect()
}

/// Emoji → spoken text.
#[derive(Clone, Debug, Default)]
pub struct EmojiDictionary {
    entries: HashMap<String, String>,
}

impl EmojiDictionary {
    /// Replaces the entries by those of a JSON file's content. False when
    /// the dictionary is empty afterwards.
    pub fn load(&mut self, json: &str) -> bool {
        self.entries.clear();
        self.append(json)
    }

    /// Adds the entries of a JSON file's content. An entry also matches its
    /// emoji without variation selectors, unless that form has an entry of
    /// its own.
    pub fn append(&mut self, json: &str) -> bool {
        let (emojis, texts) = Kind::Emoji.entry_keys();
        for (emoji, text) in pairs(&entries(json), emojis, texts) {
            self.entries.insert(emoji.to_owned(), text.to_owned());
            let plain = without_variation_selectors(emoji);
            if plain != emoji && !plain.is_empty() {
                self.entries.entry(plain).or_insert_with(|| text.to_owned());
            }
        }
        !self.entries.is_empty()
    }

    pub fn load_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.load(&json))
    }

    pub fn append_file(&mut self, path: &Path) -> bool {
        read(path).is_some_and(|json| self.append(&json))
    }

    /// Adds one entry, which wins over any other for the emoji with or
    /// without its variation selectors.
    pub fn add(&mut self, emoji: &str, text: &str) {
        if emoji.is_empty() || text.is_empty() {
            return;
        }
        self.entries.insert(emoji.to_owned(), text.to_owned());
        let plain = without_variation_selectors(emoji);
        if plain != emoji && !plain.is_empty() {
            self.entries.insert(plain, text.to_owned());
        }
    }

    /// The spoken text of an emoji; the input may carry variation selectors
    /// the entry lacks.
    pub fn find(&self, emoji: &str) -> Option<&str> {
        self.entries.get(emoji).map(String::as_str).or_else(|| {
            let plain = without_variation_selectors(emoji);
            self.entries.get(&plain).filter(|_| plain != emoji && !plain.is_empty()).map(String::as_str)
        })
    }

    pub fn clear(&mut self) {
        self.entries.clear();
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }
}

/// Text with its emoji replaced by their names. The first layer that knows
/// an emoji names it, and the longest sequence at a place wins. A name is set
/// off by one space from what it is glued to (Bravo👍! is Bravo palac gore !).
/// The text's own spaces stay as they are, and a text without an emoji comes
/// back unchanged: two spaces are how a screen reader's items are told apart
/// (`text/numbers/cells.rs`: the address of a cell after its contents). Until
/// 2026-12-23 every run of spaces came out as one and the text was trimmed,
/// so with the emoji on such an address was read as words.
pub fn replace_emojis(text: &str, layers: &[&EmojiDictionary]) -> String {
    let layers: Vec<&EmojiDictionary> = layers.iter().copied().filter(|layer| !layer.is_empty()).collect();
    if layers.is_empty() {
        return text.to_owned();
    }

    // One space after what there is so far, unless that ends in one.
    fn set_off(result: &mut String) {
        if !result.is_empty() && !result.ends_with(' ') {
            result.push(' ');
        }
    }

    let mut result = String::with_capacity(text.len() * 2);
    let mut after_name = false;
    let mut pos = 0;
    while pos < text.len() {
        let rest = &text[pos..];
        let found = (1..=MAX_EMOJI_BYTES.min(rest.len()))
            .rev()
            .filter(|&len| rest.is_char_boundary(len))
            .find_map(|len| layers.iter().find_map(|layer| layer.find(&rest[..len])).map(|spoken| (len, spoken)));
        if let Some((len, spoken)) = found {
            // The words of the name, a space between them
            for word in spoken.split(' ').filter(|word| !word.is_empty()) {
                set_off(&mut result);
                result.push_str(word);
            }
            after_name = true;
            pos += len;
        } else if let Some(c) = rest.chars().next() {
            if after_name && c != ' ' {
                set_off(&mut result);
            }
            // The space after an emoji whose name has no word is the one
            // before it: the two do not make a run the text did not have
            let doubled = after_name && c == ' ' && result.ends_with(' ');
            after_name = false;
            if !doubled {
                result.push(c);
            }
            pos += c.len_utf8();
        }
    }
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replaces_the_longest_sequence() {
        let mut d = EmojiDictionary::default();
        assert!(d.load(
            r#"{"entries": [{"emoji": "❤️", "text": "srce"}, {"emoji": "👍", "text": "palac gore"},
                           {"grapheme": "👍🏽", "phoneme": "tamni palac"}, {"emoji": "x"}]}"#
        ));
        assert_eq!(replace_emojis("Bravo👍 ❤ i ❤️!👍🏽", &[&d]), "Bravo palac gore srce i srce ! tamni palac");
        let mut user = EmojiDictionary::default();
        user.add("👍", "lajk");
        assert_eq!(replace_emojis("👍", &[&user, &d]), "lajk");
        assert_eq!(replace_emojis(" a  b ", &[&EmojiDictionary::default()]), " a  b ");
    }

    /// What the function gave until 2026-12-23: the same names, every run of
    /// spaces as one space, nothing at the ends.
    fn collapsed(text: &str) -> String {
        text.split(' ').filter(|word| !word.is_empty()).collect::<Vec<_>>().join(" ")
    }

    #[test]
    fn the_spaces_of_the_text_stay_as_they_are() {
        let mut d = EmojiDictionary::default();
        assert!(d.load(r#"{"entries": [{"emoji": "👍", "text": "palac gore"}, {"emoji": "❤️", "text": "srce"}]}"#));
        // A text without an emoji is unchanged: the two spaces after a
        // screen reader's item, a space at an end
        for text in ["Marijan  A 3  B 4  ", " a  b ", "a\n  b", "", " ", "   "] {
            assert_eq!(replace_emojis(text, &[&d]), text);
        }
        // With an emoji the text's own spaces stay too, and a name gets one
        // space only where it is glued to something
        assert_eq!(replace_emojis("Marijan 👍  A 3  B 4  ", &[&d]), "Marijan palac gore  A 3  B 4  ");
        assert_eq!(replace_emojis("a👍b", &[&d]), "a palac gore b");
        assert_eq!(replace_emojis("a 👍 b", &[&d]), "a palac gore b");
        assert_eq!(replace_emojis("a  👍  b", &[&d]), "a  palac gore  b");
        assert_eq!(replace_emojis("👍❤👍", &[&d]), "palac gore srce palac gore");
        assert_eq!(replace_emojis(" 👍 ", &[&d]), " palac gore ");
        assert_eq!(replace_emojis("a\n👍\nb", &[&d]), "a\n palac gore \nb");
        // A name never brings a run of spaces of its own
        let mut user = EmojiDictionary::default();
        user.add("👍", " palac   gore ");
        user.add("❤", " ");
        assert_eq!(replace_emojis("a👍b", &[&user]), "a palac gore b");
        assert_eq!(replace_emojis("a❤b", &[&user]), "a b");
        assert_eq!(replace_emojis("a ❤ b", &[&user]), "a b");
        assert_eq!(replace_emojis("a  ❤  b", &[&user]), "a   b");
        // Nothing but the spaces differs from what the function gave before
        for text in ["Bravo👍  ❤ i ❤️!👍🏽", " 👍  a ", "a\t👍\n❤ b", "👍👍  👍", "x  y", "  ❤️  "]
        {
            let old = collapsed(&collapsed_names(text, &d));
            assert_eq!(collapsed(&replace_emojis(text, &[&d])), old, "{text:?}");
        }
    }

    /// The names put in as the function did it until 2026-12-23, a space
    /// before and after each.
    fn collapsed_names(text: &str, d: &EmojiDictionary) -> String {
        let mut result = String::new();
        let mut pos = 0;
        while pos < text.len() {
            let rest = &text[pos..];
            let found = (1..=MAX_EMOJI_BYTES.min(rest.len()))
                .rev()
                .filter(|&len| rest.is_char_boundary(len))
                .find_map(|len| d.find(&rest[..len]).map(|spoken| (len, spoken)));
            if let Some((len, spoken)) = found {
                if !result.is_empty() && !result.ends_with(' ') {
                    result.push(' ');
                }
                result.push_str(spoken);
                result.push(' ');
                pos += len;
            } else if let Some(c) = rest.chars().next() {
                result.push(c);
                pos += c.len_utf8();
            }
        }
        result
    }
}
