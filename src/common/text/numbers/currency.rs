//! Currency amounts: grouping, signs and affixes on either side of the
//! number, read as words before the punctuation is segmented.

use super::scan::{Out, Text, group_value, latin, part_break};
use super::{NumberReader, PriceRange};

/// A currency, by its place in the language's unit table.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Currency {
    Euro = 1,
    Dollar = 2,
}

/// The ways a currency is written: its sign or its code.
const TOKENS: [(&str, Currency, bool); 4] = [
    ("€", Currency::Euro, false),
    ("$", Currency::Dollar, false),
    ("EUR", Currency::Euro, true),
    ("USD", Currency::Dollar, true),
];

/// Whether an amount may start at `pos`: not inside a word, an identifier or
/// another number.
fn is_amount_boundary(t: Text, pos: usize) -> bool {
    if pos == 0 || t.blanks_begin(pos) != pos {
        return true;
    }
    // (a sign sets it off: ≈20 EUR, •€20)
    let inside = |c: char| c.is_alphanumeric() || matches!(c, '\u{2010}'..='\u{2015}') || "_/-+.,".contains(c);
    !t.str(0, pos).chars().next_back().is_some_and(inside)
}

/// The start of a minus that ends at `end` (hyphen, minus sign or en dash),
/// `end` when there is none.
fn minus_before(t: Text, end: usize) -> usize {
    if end > 0 && t.at(end - 1) == b'-' {
        end - 1
    } else if t.has_before(end, "\u{2212}") || t.has_before(end, "\u{2013}") {
        end - 3
    } else {
        end
    }
}

/// Whether text of the same line stands before `pos`, written on to it or with
/// one blank between: a word, a number, a currency, a closing bracket or
/// quotation mark, the end of a sentence. A dash or a bracket there goes on
/// with that text and says nothing of the amount behind it.
///
/// Two blanks and a tab end a screen reader's item or the cell of a table, so
/// what follows them stands at a beginning, as after a line break, a colon or
/// a bullet.
fn stands_behind_text(t: Text, pos: usize) -> bool {
    // The marks of SSML and voice tags are no text of the line, nor are the
    // asterisks of **Pizza** - 8 € and characters that are not seen
    let marks = |c: char| matches!(c, '\u{FDD0}'..='\u{FDEF}' | '*' | '_' | '\u{AD}' | '\u{200B}'..='\u{200F}' | '\u{2060}' | '\u{FEFF}');
    let before = t.str(0, pos).trim_end_matches(marks);
    let line = before.strip_suffix(' ').unwrap_or(before);
    let set_off = line.len() < before.len();
    let line = line.trim_end_matches(marks);
    line.chars().next_back().is_some_and(|c| match c {
        '$' | '¢' | '£' | '¥' | '\u{20A0}'..='\u{20CF}' => true, // (the currency signs, € among them)
        '%' | '°' | '©' | '®' | '™' | ')' | ']' | '}' | '.' | '!' | '?' | '…' => true,
        // Written on to the amount it is the opening one: "(30 €)"
        '"' | '\'' | '“' | '”' | '’' | '»' | '«' | '′' | '″' => set_off,
        // Disney+ - 8 €, A++ - 399 €
        '+' | '#' => line.trim_end_matches(c).ends_with(char::is_alphanumeric),
        // The accent of a letter written apart, an emoji. Of the older signs
        // only the few that are no bullets: ☔☕⚡⚽⚾⛄⛅⛲⛳⛵⛺⛽⭐
        '\u{300}'..='\u{36F}' | '\u{FE0F}' | '\u{1F000}'.. => true,
        '\u{2614}' | '\u{2615}' | '\u{26A1}' | '\u{26BD}' | '\u{26BE}' | '\u{26C4}' | '\u{26C5}' => true,
        '\u{26F2}' | '\u{26F3}' | '\u{26F5}' | '\u{26FA}' | '\u{26FD}' | '\u{2B50}' => true,
        // A price written 8,-
        '-' | '\u{2013}' | '\u{2014}' | '\u{2212}' => line
            .trim_end_matches(['-', '\u{2013}', '\u{2014}', '\u{2212}'])
            .strip_suffix([',', '.'])
            .is_some_and(|price| price.ends_with(|c: char| c.is_ascii_digit())),
        _ => c.is_alphanumeric(),
    })
}

/// Whether the blanks from `from` to `to` end a screen reader's item or the
/// cell of a table: a tab, or more than one.
fn is_gap(t: Text, from: usize, to: usize) -> bool {
    let blanks = t.str(from, to);
    blanks.contains('\t') || blanks.chars().count() > 1
}

/// Whether the hyphen or en dash from `sign` to `stop`, with what it could be
/// the sign of at `next`, goes on from text before it. So does one that is a
/// cell of its own, whatever the cell before it holds, or an item of its own
/// (Pizza, -, 8 €), behind another such one too. A tab before it and blanks
/// behind it are the sign of an amount that fills its cell.
fn goes_on_from_text(t: Text, sign: usize, stop: usize, next: usize) -> bool {
    let before = t.blanks_begin(sign);
    let cell = |from, to| t.str(from, to).contains('\t');
    let alone = if cell(before, sign) {
        cell(stop, next) && before > 0 && t.at(before - 1) != b'\n'
    } else {
        is_gap(t, before, sign)
            && is_gap(t, stop, next)
            && !cell(stop, next)
            && (stands_behind_text(t, before) || minus_before(t, before) != before)
    };
    alone || stands_behind_text(t, sign)
}

/// Whether the currency before the sign or bracket at `pos` belongs to the
/// amount at `i` behind it: $ - 2,150.00, $(2,150.00). Not the currency an
/// earlier amount was read with, which the output no longer ends with (20 $ -
/// 30), nor one set off before an amount with its own (EUR - 20 €; $-30 USD is
/// one amount).
fn is_own_prefix(t: Text, pos: usize, i: usize, out: &Out) -> bool {
    let end = t.blanks_begin(pos);
    TOKENS.iter().any(|&(text, _, code)| {
        t.has_before(end, text)
            && (!code || is_amount_boundary(t, end - text.len()))
            && out.0.ends_with(t.bytes(end - text.len(), i))
    }) && (end == pos || currency_at(t, t.skip_spaces(scan_amount(t, i).end)).is_none())
}

/// Whether the hyphen or en dash from `sign` to `stop` is a dash between what
/// stands before it and the amount at `i`, whose prefix currency, if it has
/// one, begins at `start`: €20 - €30, 20 - 30 €, Pizza - 8 €, and written
/// together €20-€30, 20 EUR-30 EUR. Until 2026-12-24 (I-106) most of these had
/// a *minus*.
///
/// A minus is written on to its number and a dash has a space on both sides
/// (Hrvatski pravopis, Crtica: <https://pravopis.hr/pravilo/crtica/69/>), so
/// Konzum -30,00 € is negative. So is an amount at a beginning (- 30 €,
/// Stanje: - 30 €) and one behind the minus sign itself, U+2212.
fn is_dash(t: Text, sign: usize, stop: usize, start: usize, i: usize, out: &Out) -> bool {
    let set_off = t.blanks_begin(sign) != sign;
    !t.has(sign, "\u{2212}")
        && if set_off { stop < start } else { start < i || currency_ends(t, sign) }
        && goes_on_from_text(t, sign, stop, start)
        && (start < i || !is_own_prefix(t, sign, i, out))
}

/// Where a remark on the text before it begins, if the bracket at `open` holds
/// one: at the bracket, or at a dash between the two. Pizza (8 €), 100 $
/// (92 €), Karta - (20 €), Cijena u USD ($20), where the amount has a currency
/// of its own (`prefixed`). Accounts write a negative amount in brackets on its
/// own: (30 €), Stanje: (30 €), $(2,150.00), and behind another: (30 €) (20 €).
fn remark_begin(t: Text, open: usize, i: usize, prefixed: bool, out: &Out) -> Option<usize> {
    let stop = t.blanks_begin(open);
    let sign = minus_before(t, stop);
    let dash =
        sign < stop && stop < open && !is_gap(t, stop, open) && t.blanks_begin(sign) < sign && !t.has(sign, "\u{2212}");
    let pos = if dash { sign } else { open };
    // The bracket of an accounting negative is no longer in the output
    let is_next = t.has_before(stop, ")") && !out.0.ends_with(t.bytes(stop - 1, i));
    (stands_behind_text(t, pos) && !is_next && (prefixed || !is_own_prefix(t, pos, i, out))).then_some(pos)
}

/// Whether a currency ends at `pos`.
fn currency_ends(t: Text, pos: usize) -> bool {
    TOKENS.iter().any(|&(text, _, code)| t.has_before(pos, text) && (!code || is_amount_boundary(t, pos - text.len())))
}

/// Whether the number that ends at `pos` was read with a currency: one behind
/// it, or one before it.
fn has_currency(t: Text, pos: usize) -> bool {
    if !t.is_digit(pos.wrapping_sub(1)) {
        return currency_ends(t, pos);
    }
    let mut begin = pos;
    loop {
        // (€1 000: the blank of the thousands)
        let blanks = t.blanks_begin(begin);
        if begin > 0 && (t.is_digit(begin - 1) || matches!(t.at(begin - 1), b'.' | b',' | b'\'')) {
            begin -= 1;
        } else if t.has_before(begin, "’") {
            begin -= "’".len();
        } else if blanks != begin && t.is_digit(blanks.wrapping_sub(1)) {
            begin = blanks;
        } else {
            return currency_ends(t, blanks) && scan_amount(t, begin).end == pos;
        }
    }
}

/// The end of a minus that starts at `pos` (hyphen or minus sign), `pos`
/// when there is none.
fn minus_end(t: Text, pos: usize) -> usize {
    if t.at(pos) == b'-' {
        pos + 1
    } else if t.has(pos, "\u{2212}") {
        pos + 3
    } else {
        pos
    }
}

/// Whether the minus from `sign` to `stop` belongs to the amount before it,
/// which ends with its currency at `amount_end` (2.150,00 €-).
///
/// Not where the text goes on behind it: a word, a number or a dollar sign,
/// and what is opened there, a bracket or a quotation: Karta 20 € - (novo),
/// 20 EUR - "akcija". Until 2026-12-24 those two were read as negative. A
/// bracket behind a minus written on to the currency is a remark about the
/// balance (2.150,00 €- (dug)), unless it is written on to the minus. The end
/// of a line ends the amount as the end of the text does, and so does the end
/// of a cell or an item, for a minus written on to the currency; a hyphen that
/// is a cell or an item of its own is no sign. Nor is that of an arrow:
/// 939 € -> 799 €.
fn is_trailing_minus(t: Text, amount_end: usize, sign: usize, stop: usize) -> bool {
    let next = t.skip_spaces(stop);
    if t.at(stop) == b'>' || is_gap(t, amount_end, sign) && !t.has(sign, "\u{2212}") {
        return false;
    }
    if sign == amount_end && is_gap(t, stop, next) {
        return true;
    }
    if next < t.len() && (t.is_word(next) || t.at(next) == b'$') {
        return false;
    }
    let behind = if sign == amount_end { stop } else { next };
    // „ and ‚ open and an ellipsis goes on, the others can close: „Stanje 20 €-“
    if t.is_quotation(behind) {
        let mark = t.str(behind, t.len()).chars().next();
        return mark.is_some_and(|c| !matches!(c, '„' | '‚' | '…') && !t.is_word(behind + c.len_utf8()));
    }
    match t.at(behind) {
        b'(' | b'[' | b'{' | b'-' => false,
        // One that closes has no word right behind it
        b'"' | b'\'' | b'*' | b'_' | b'#' | b'@' => !t.is_word(behind + 1),
        _ => true,
    }
}

/// Digit mode has no grammatical hook to expand a unary minus. Make it a
/// word before punctuation is segmented, preserving T-2, ranges and phones,
/// and a dash: one set off by blanks that goes on from text before it (Radno
/// vrijeme 8:00 - 16:00, Poglavlje - 5, 20 - 30) and one after a price written
/// on to either side (€20- 30, 20$-30). Until 2026-12-24 (I-111) only a dash
/// after a price was one; the whole-number mode never had a minus there.
pub(super) fn read_digit_mode_minus(t: Text, i: usize, out: &mut Out) {
    let end = t.blanks_begin(i);
    let start = minus_before(t, end);
    if start == end {
        return; // (before anything that looks back along the line)
    }
    let before = t.blanks_begin(start);
    // (20 $ -30 is negative, and so is $-30 in a text convert() does not take
    // for an amount)
    let is_dash = !t.has(start, "\u{2212}")
        && match (before < start, end < i) {
            (true, true) => true,
            (true, false) => false,
            (false, _) => has_currency(t, before),
        }
        && !is_own_prefix(t, start, i, out);
    if is_dash && goes_on_from_text(t, start, end, i) {
        // Nothing else would keep the digits of the two numbers apart: 20 - 30
        // is not 2030
        if before < start && t.is_digit(before.wrapping_sub(1)) && !has_currency(t, before) && !out.is_behind_comma() {
            out.trim_blanks();
            out.push_str(&part_break());
        }
        return;
    }
    if is_amount_boundary(t, start) && out.take_back(t.bytes(start, i)) {
        out.push_str("minus ");
    }
}

/// The currency written at `pos`, and its end.
fn currency_at(t: Text, pos: usize) -> Option<(Currency, usize)> {
    TOKENS.iter().find_map(|&(text, currency, code)| {
        let stop = pos + text.len();
        // (a no-break space and an en dash are no letters: 20 EUR–30 EUR)
        let goes_on = code && t.is_word(stop) && t.skip_spaces(stop) == stop && !t.has(stop, "\u{2013}");
        (t.has(pos, text) && !goes_on).then_some((currency, stop))
    })
}

/// The digit groups of an amount and what separates them: '.', ',', ' ' or
/// an apostrophe (straight or curly).
#[derive(Default)]
struct Amount<'a> {
    groups: Vec<&'a str>,
    separators: Vec<u8>,
    end: usize,
}

fn scan_amount(t: Text, i: usize) -> Amount {
    let mut a = Amount::default();
    let mut pos = i;
    loop {
        let stop = t.digits_end(pos);
        a.groups.push(t.str(pos, stop));
        a.end = stop;
        if a.groups.len() > 105 {
            return Amount::default(); // the engine's centillion limit
        }
        let (separator, next) = match t.at(stop) {
            separator @ (b'.' | b',' | b'\'') => (separator, stop + 1),
            _ if t.has(stop, "’") => (b'\'', stop + 3),
            // (one blank: with two or a tab the next number is another item's, Kruh   2   150 €;
            // ISSUES.md I-268)
            b' ' => (b' ', stop + 1),
            _ => (0, stop),
        };
        if next == stop || !t.is_digit(next) {
            break;
        }
        // Whitespace can separate unrelated values. Only exact groups of
        // three are candidates; newlines never join an amount.
        if matches!(separator, b' ' | b'\'') && (a.groups[0].len() > 3 || t.digits_end(next) - next != 3) {
            break;
        }
        a.separators.push(separator);
        pos = next;
    }
    a
}

/// How many groups of an amount are its whole number, and whether the last one is
/// its cents; nothing where the groups make no number.
fn whole_groups(a: &Amount, no_cents: bool, currency: Option<Currency>) -> Option<(usize, bool)> {
    let first_separator = a.separators.first().copied().unwrap_or(0);
    let last_separator = a.separators.last().copied().unwrap_or(0);
    let last_group = *a.groups.last()?;
    let mut decimal = false;
    if !no_cents && matches!(last_separator, b'.' | b',') {
        let repeated = a.separators.iter().position(|&s| s == last_separator) != Some(a.separators.len() - 1);
        if !repeated {
            // (a zero is no group of thousands: 0.500 € was petsto eura, ISSUES.md I-135)
            let after_zero = a.groups[0] == "0";
            decimal = a.separators.len() > 1 || last_separator == b',' || last_group.len() != 3 || after_zero;
            // A single separator with three following digits is ambiguous.
            // Keep local dot grouping; a dollar amount also accepts the
            // common US comma grouping ($2,150). €2,150 stays decimal.
            if a.separators.len() == 1
                && last_separator == b','
                && last_group.len() == 3
                && !after_zero
                && currency == Some(Currency::Dollar)
            {
                decimal = false;
            }
        }
    }
    let integer_groups = a.groups.len() - usize::from(decimal);
    if integer_groups > 1
        && (a.groups[0].len() > 3
            || a.groups[0].starts_with('0')
            || (1..integer_groups).any(|k| a.groups[k].len() != 3 || a.separators[k - 1] != first_separator))
    {
        return None;
    }
    Some((integer_groups, decimal))
}

/// The second amount of a range whose currency stands before the first, €5–10,
/// $1.000-2.000: its whole number, its cents and its end. `end` is the end of the
/// first one, `whole` and `cents` its value. The dash is written on to both, the
/// second is the greater and has no currency of its own (€20-€30 are two
/// amounts), and no word of a scale follows, which would belong to both ($5–10
/// milijuna).
fn prefixed_range_end<'a>(
    t: Text<'a>,
    end: usize,
    (whole, cents): (&str, Option<&str>),
    currency: Currency,
) -> Option<(String, Option<&'a str>, usize)> {
    const SCALES: [&str; 6] = ["mil", "mlrd", "tis", "hilj", "bil", "mrd"];
    let next = if t.at(end) == b'-' {
        end + 1
    } else if t.has(end, "\u{2013}") || t.has(end, "\u{2014}") {
        end + 3
    } else {
        return None;
    };
    if !t.is_digit(next) || t.date_at(next) {
        return None;
    }
    let a = scan_amount(t, next);
    let (groups, decimal) = whole_groups(&a, false, Some(currency))?;
    let behind = t.skip_spaces(a.end);
    let written_on = t.is_word(a.end)
        || matches!(t.at(a.end), b'-' | b'/' | b'_' | b'\'')
        || t.is_colon_in_number(a.end)
        || matches!(t.at(a.end), b'.' | b',') && matches!(t.at(a.end + 1), b'-' | b'0'..=b'9');
    let word = latin(t.next_word(a.end).word);
    if written_on
        || t.at(behind) == b'%'
        || currency_at(t, behind).is_some()
        || SCALES.iter().any(|scale| word.starts_with(scale))
    {
        return None;
    }
    let right = a.groups[..groups].concat();
    let right_cents = if decimal { a.groups.last().copied() } else { None };
    let value = |whole: &str, cents: Option<&str>| {
        (whole.len() <= 15).then(|| (whole.parse::<u64>().ok(), format!("{:0<6}", cents.unwrap_or(""))))
    };
    (value(whole, cents)? < value(&right, right_cents)?).then_some((right, right_cents, a.end))
}

/// The end of the mark that says an amount has no cents, where it stands behind
/// the number that ends at `end`: a comma or a period and a dash or two hyphens
/// in place of the digits, 8,- € 8,-- € 8,– € 8.- €.
///
/// Behind an amount with its currency before it (`prefixed`) nothing else of
/// the number may follow (€8,-5), and the second hyphen of €20,--€30 is the
/// range's.
fn no_cents_end(t: Text, end: usize, prefixed: bool) -> Option<usize> {
    if !matches!(t.at(end), b',' | b'.') {
        return None;
    }
    let dash = end + 1;
    let goes_on = |stop| t.is_digit(stop) || currency_at(t, stop).is_some();
    let stop = if ["\u{2013}", "\u{2014}", "\u{2212}"].iter().any(|long| t.has(dash, long)) {
        dash + 3
    } else if t.has(dash, "--") && !(prefixed && goes_on(dash + 2)) {
        dash + 2
    } else if t.at(dash) == b'-' {
        dash + 1
    } else {
        return None;
    };
    (!prefixed || !t.at(stop).is_ascii_alphanumeric()).then_some(stop)
}

/// Whether the number at `i` is an amount with its currency behind it: 20 €,
/// 1.250,- EUR. Not where that is the next number's: 567 €20.
pub(super) fn is_price(t: Text, i: usize) -> bool {
    let end = scan_amount(t, i).end;
    let end = no_cents_end(t, end, false).unwrap_or(end);
    currency_at(t, t.skip_spaces(end)).is_some_and(|(_, stop)| !t.is_digit(t.skip_spaces(stop)))
}

/// Whether an amount with its currency before it begins at `pos`: €20, EUR 20.
pub(super) fn is_prefixed_price(t: Text, pos: usize) -> bool {
    currency_at(t, pos).is_some_and(|(_, stop)| t.is_digit(t.skip_spaces(stop)))
}

/// Whether the currency that ends at `stop`, behind a number and a hyphen or an
/// en dash, is the one of the number that follows: 20 - EUR 30. In 30,00- EUR
/// 24.12.2026. and 2.150,00- € 3.000,00 € it is not, and the sign is the
/// minus of the amount before it (`set_off`: a blank stands before the sign).
/// Nor where what follows is no amount: a date, a time, a percentage, an
/// ordinal, a number that begins with a zero.
fn is_next_prefix(t: Text, stop: usize, set_off: bool) -> bool {
    let next = t.skip_spaces(stop);
    if !t.is_digit(next) || !set_off && next != stop || is_gap(t, stop, next) || t.parse_date(next).is_some() {
        return false;
    }
    let a = scan_amount(t, next);
    let behind = t.skip_spaces(a.end + 1);
    let is_day = t.at(a.end) == b'.'
        && match a.groups[..] {
            // 24.12.
            [day, month] => {
                a.separators == [b'.'] && (1..=31).contains(&group_value(day)) && (1..=12).contains(&group_value(month))
            }
            // 24. 12., 24. prosinca, 2. rata
            [_] => {
                behind > a.end + 1
                    && t.str(behind, t.len()).starts_with(|c: char| c.is_ascii_digit() || c.is_lowercase())
            }
            _ => false,
        };
    let is_time = t.at(a.end) == b':' && t.is_digit(a.end + 1);
    let is_code = a.groups.first().is_some_and(|group| group.len() > 1 && group.starts_with('0'));
    let after = t.skip_spaces(a.end);
    !is_day && !is_time && !is_code && t.at(after) != b'%' && currency_at(t, after).is_none()
}

/// A currency amount at `i`, or a grouped decimal that can be nothing else
/// ("2.150,00"). Writes its words and returns its end.
///
/// CLDR UTS #35, Numbers: decimal/group symbols are locale-specific;
/// currency and sign affixes may occur on either side, and accounting
/// negatives use parentheses. Recognize structure, then speak semantic
/// words so punctuation settings cannot silence the sign or currency.
/// <https://unicode.org/reports/tr35/tr35-numbers.html#Number_Format_Patterns>
pub(super) fn convert(r: &NumberReader, t: Text, i: usize, out: &mut Out, by_digit: bool) -> Option<usize> {
    let mut currency = None;
    let mut start = i;
    let (mut negative, mut positive) = (false, false);
    // The bracket of an accounting negative, and where the amount in it begins
    let mut bracket: Option<(usize, usize)> = None;
    // The dash or bracket (or the dash before it) that belongs to the text
    // before the amount
    let mut dash = None;
    let mut remark = None;
    for _ in 0..3 {
        let end = t.blanks_begin(start);
        let signed = negative || positive;
        let sign = minus_before(t, end);
        // (not the minus an earlier amount was read with: 30,00 €- in one cell
        // and (500 €) in the next)
        if !signed && sign != end && out.0.ends_with(t.bytes(sign, i)) {
            if bracket.is_none() && is_dash(t, sign, end, start, i, out) {
                dash = Some(sign);
                break;
            }
            start = sign;
            negative = true;
        } else if !signed && end > 0 && t.at(end - 1) == b'+' {
            start = end - 1;
            positive = true;
        } else if bracket.is_none() && end > 0 && t.at(end - 1) == b'(' {
            let open = end - 1;
            remark = remark_begin(t, open, i, currency.is_some(), out);
            if remark.is_some() {
                break;
            }
            bracket = Some((open, start));
            start = open;
        } else {
            let token = TOKENS.iter().filter(|_| currency.is_none()).find(|&&(text, _, code)| {
                let begin = end.wrapping_sub(text.len());
                // A code behind a sign: EUR 20-EUR 30, where the hyphen is the
                // range's, and Stanje: -EUR 30
                let signed_code = || {
                    let sign = minus_before(t, begin);
                    if t.is_digit(sign.wrapping_sub(1)) || currency_ends(t, sign) {
                        sign != begin && !t.has(sign, "\u{2212}")
                    } else {
                        sign != begin && is_amount_boundary(t, sign)
                    }
                };
                t.has_before(end, text)
                    && (!code || is_amount_boundary(t, begin) || signed_code())
                    // Not the currency an earlier amount was read with: 1.000 €
                    // in one cell and (500 €) in the next
                    && out.0.ends_with(t.bytes(begin, i))
            });
            let Some(&(text, found, _)) = token else { break };
            currency = Some(found);
            start = end - text.len();
        }
    }
    if dash.is_none() && !is_amount_boundary(t, start) {
        return None;
    }
    let prefix = currency;
    let a = scan_amount(t, i);
    let last_group = *a.groups.last()?;
    let mut end = a.end;
    // 8,- € and € 8,-: until 2026-12-24 (I-108) the currency was not the
    // amount's, and in 8,- € - 10,- € it was taken for the next one's
    let no_cents = no_cents_end(t, end, currency.is_some())
        .filter(|&stop| currency.is_some() || currency_at(t, t.skip_spaces(stop)).is_some());
    end = no_cents.unwrap_or(end);
    if currency.is_none() {
        let affix = t.skip_spaces(end);
        let mut after = currency_at(t, affix);
        // Some exports put the sign between the amount and its currency:
        // 2.150,00- € (CLDR negative suffix patterns).
        if after.is_none() && !negative && !positive {
            let sign_end = minus_end(t, affix);
            if sign_end > affix {
                let is_minus = t.has(affix, "\u{2212}");
                after = currency_at(t, t.skip_spaces(sign_end)).filter(|&(_, stop)| {
                    is_minus || !is_gap(t, a.end, affix) && !is_next_prefix(t, stop, affix > a.end)
                });
                negative = after.is_some();
            }
        }
        if let Some((found, stop)) = after {
            currency = Some(found);
            end = stop;
        }
    }
    // A trailing minus is financial notation only with an explicit currency.
    // Between two dashes set off by spaces the amount is part of a sentence:
    // Karta - 20 € - novo, Karta - 20 € -.
    if currency.is_some() && !negative && !positive {
        let sign = t.skip_spaces(end);
        let stop = minus_end(t, sign);
        if stop > sign && (dash.is_none() || sign == end) && is_trailing_minus(t, end, sign, stop) {
            negative = true;
            end = stop;
        }
    }
    if let Some((open, inside)) = bracket {
        let close = t.skip_spaces(end);
        let closed = t.at(close) == b')';
        if currency.is_none() {
            // Bare parenthesized numbers are not accounting balances: (1.234,56) is read as
            // the number is without them, which Slovenian did not (ISSUES.md I-308)
            if start < open {
                return None; // -(1.234,56)
            }
            start = inside;
        } else if start == open && (positive || !closed) {
            start = inside; // (+20 €), (€20 - €30), (€8 po komadu)
        } else if closed {
            end = close + 1;
            negative = !positive;
        } else {
            return None;
        }
    }
    // The en dash of a range is no letter (€20–€30), nor is a unit the rest of an identifier
    // (1.234,56kg)
    let in_range = !negative && t.has(end, "\u{2013}");
    let letters = t.letters_at(end);
    let unit = currency.is_none() && (1..=3).contains(&letters.len()) && !t.is_word(end + letters.len());
    if t.skip_spaces(end) == end
        && !in_range
        && (t.is_word(end) && !unit
            || t.at(end) == b'_'
            || t.is_colon_in_number(end)
            || t.is_separator_between_digits(end))
    {
        return None;
    }

    let (first_separator, last_separator) =
        (a.separators.first().copied().unwrap_or(0), a.separators.last().copied().unwrap_or(0));
    let (integer_groups, decimal) = whole_groups(&a, no_cents.is_some(), currency)?;
    // Without a currency marker only an unambiguous grouped decimal is
    // monetary here. Leave times, dates, identifiers and ordinary number
    // grammar to their existing paths, including spaced phone digits.
    if currency.is_none()
        && (!decimal
            || integer_groups < 2
            || !matches!(last_separator, b',' | b'.')
            || t.unit_at(end, r.units(), "").is_some())
    {
        return None;
    }
    if decimal && integer_groups > 1 && last_separator == first_separator {
        return None;
    }

    let whole = a.groups[..integer_groups].concat();
    let unit = &r.units()[currency.map_or(0, |currency| currency as usize)];
    let counted = if currency.is_none() || decimal {
        String::new()
    } else {
        r.grammar.currency_amount(r, t, dash.or(remark).unwrap_or(start), &whole, unit)
    };
    let mut words = if by_digit {
        let fraction =
            if decimal { r.separator_words(b',').to_owned() + &r.digit_names(last_group) } else { String::new() };
        r.digit_names(&whole) + &fraction
    } else if !decimal {
        counted.clone()
    } else {
        r.grammar.decimal(r, &whole, last_group)
    };
    // €5–10: pet do deset eura; until 2026-12-25 (ISSUES.md I-153) pet eura
    // deset, which is heard as 5,10
    let mut range_words = None;
    if let Some(prefix) = prefix
        && !by_digit
        && !negative
        && !positive
        && no_cents.is_none()
        && end == a.end
    {
        let left = (whole.as_str(), decimal.then_some(last_group));
        if let Some((right, cents, stop)) = prefixed_range_end(t, end, left, prefix) {
            let range = PriceRange { left, right: (&right, cents), unit };
            range_words = r.grammar.currency_range(r, t, start, &range).map(|words| (words, stop));
        }
    }
    if let Some((range, stop)) = range_words {
        words = range;
        end = stop;
    } else if currency.is_some() && (by_digit || decimal) {
        words.push(' ');
        words += if decimal { unit.genitive_singular } else { &counted[counted.rfind(' ').map_or(0, |at| at + 1)..] };
    }
    // A preceding affix may already belong to an earlier number (1€2€).
    // Only replace literal input still present at the end of the output.
    if !out.take_back(t.bytes(start, i)) {
        return None;
    }
    let behind_number = |pos| t.is_digit(t.blanks_begin(pos).wrapping_sub(1)) && !has_currency(t, t.blanks_begin(pos));
    if dash.or(remark).is_some_and(behind_number) && !out.is_behind_comma() {
        // Nothing would keep a number without a currency apart from the
        // amount: Soba 300 - 50 € and Soba 300 (50 €) were 350 euros
        out.trim_blanks();
        out.push_str(&part_break());
    }
    out.set_off();
    if negative {
        out.push_str("minus ");
    } else if positive {
        out.push_str("plus ");
    }
    out.push_str(&words);
    Some(end)
}
