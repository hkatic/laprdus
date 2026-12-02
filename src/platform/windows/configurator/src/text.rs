//! The texts of the string tables and the numbers written into them.

use crate::ids::IDS_VALUE_PERCENT;
use crate::win32::{self, Window};

/// Sets the texts of a dialog's controls from the string table: pairs of
/// control id and string id. A missing string leaves the template's text.
pub fn set_texts(dialog: Window, texts: &[(u16, u16)]) {
    for &(control, string) in texts {
        let text = win32::string(string);
        if !text.is_empty() {
            dialog.item(control).set_text(&text);
        }
    }
}

/// The format strings of the string tables: `%d` and `%%`, each `%d` taking
/// the next number. Since 2026-12-02 every value is a whole number: a
/// percentage, milliseconds, words per minute.
pub fn printf(format: &str, numbers: &[i32]) -> String {
    let mut out = String::new();
    let mut numbers = numbers.iter();
    let mut chars = format.chars();
    while let Some(c) = chars.next() {
        if c != '%' {
            out.push(c);
            continue;
        }
        match chars.next() {
            Some('d') => {
                if let Some(value) = numbers.next() {
                    out += &value.to_string();
                }
            }
            Some('%') => out.push('%'),
            Some(other) => out.extend(['%', other]),
            None => out.push('%'),
        }
    }
    out
}

/// The first "%s" of a resource string replaced by a text; the text appended
/// when there is none.
pub fn insert(format: &str, argument: &str) -> String {
    if format.contains("%s") { format.replacen("%s", argument, 1) } else { format.to_owned() + argument }
}

/// "50%" or "50 %", as the UI language writes it.
pub fn percent(value: i32) -> String {
    let format = win32::string(IDS_VALUE_PERCENT);
    printf(if format.is_empty() { "%d%%" } else { &format }, &[value])
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_formats_of_the_string_tables() {
        assert_eq!(printf("%d%%", &[50]), "50%");
        assert_eq!(printf("%d %%", &[50]), "50 %");
        assert_eq!(printf("%d ms", &[100]), "100 ms");
        assert_eq!(printf("%d %% (do %d riječi/min)", &[50, 350]), "50 % (do 350 riječi/min)");
        assert_eq!(printf("100%", &[]), "100%");
        assert_eq!(printf("%d and %d", &[1]), "1 and ");
        assert_eq!(printf("%s %x", &[1]), "%s %x");
    }

    #[test]
    fn a_reason_goes_where_the_string_asks() {
        assert_eq!(insert("Unos nije ispravan: %s", "nema naglaska"), "Unos nije ispravan: nema naglaska");
        assert_eq!(insert("Invalid: ", "why"), "Invalid: why");
        assert_eq!(insert("%s (%s)", "100%d"), "100%d (%s)");
    }
}
