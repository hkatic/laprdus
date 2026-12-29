//! What is written apart or with a zero before it and read together: the dash of a range
//! with a blank on each side, the hours 08-16 and the scale 1:25 000. It is brought to
//! the form the rules of the numbers know, before they read the text (a review of
//! 2026-12-28, ISSUES.md I-238 to I-243):
//!
//! | written | read as | where |
//! |---|---|---|
//! | `15. 3. – 20. 3. 2024.` | `15. 3.–20. 3. 2024.` | two dates, the second the later |
//! | `8.00 - 16.00`, `8:00 - 16:00` | `8.00–16.00` | beside a word of time |
//! | `08-16h`, `00-24` | `8 do 16h`, `0 do 24` | beside a word of time |
//! | `od 100 - 200 eura` | `od 100–200 eura` | behind *od*, the second the greater |
//! | `1. lipnja–31. kolovoza` | `1. lipnja – 31. kolovoza` | two months, two times; *do* behind *od* |
//! | `1:25 000`, `1:25.000` | `1:25000` | a scale, no clock time |
//! | `12. TRAVNJA 2024.` | `12. travnja 2024.` | a month behind its day |
//! | `05. siječnja 2026.` | `5. siječnja 2026.` | a day before its month |
//! | `od 08 do 16 sati`, `08h` | `od 8 do 16 sati`, `8h` | before a word of time |
//!
//! Everywhere else a dash with blanks stays the dash between two parts of a sentence.

use super::scan::{Text, group_value, is_year, latin, strip_zeros};

/// The words by which a language knows a range.
pub(crate) struct RangeWords {
    /// The prepositions behind which two numbers are a range, with the word that joins them
    /// where it is not that of the dash: od 100 - 200 eura, između 6 - 8 (šest i osam).
    pub between: &'static [(&'static str, &'static str)],
    /// Whether the rules join a range with its unit on both numbers behind such a preposition
    /// themselves, in its case: med petimi in desetimi stopinjami Celzija.
    pub declines_units: bool,
    /// Whether a word, in small letters, stands before opening hours: vrijeme, radi, petkom.
    pub is_time: fn(&str) -> bool,
    /// The words behind an hour: h, sati.
    pub after_time: &'static [&'static str],
    /// Whether a word, in small Latin letters, is a month in the genitive.
    pub is_month: fn(&str) -> bool,
    /// Whether it is a month in any case: siječnja, siječanj, siječnju.
    pub names_month: fn(&str) -> bool,
    /// The months as programs shorten them: 5. sij 2026.
    pub short_months: &'static [&'static str],
}

/// A stretch of the text and what stands for it.
struct Change {
    begin: usize,
    end: usize,
    written: String,
}

/// The dash of a range that is written on to both numbers.
const JOINED: &str = "\u{2013}";

/// The text with its ranges, hours and scales written together; nothing when it has none
/// written otherwise.
pub(super) fn close(t: Text, words: &RangeWords) -> Option<String> {
    let days = rewrite(t, |i| if t.at(i) == b'0' { day(t, i, words).or_else(|| hour(t, i, words)) } else { None });
    let t = days.as_deref().map_or(t, |text| Text(text, t.1));
    let closed = rewrite(t, |i| match t.at(i) {
        b':' => scale(t, i),
        b'-' | 0xE2 => t.behind_dash(i).and_then(|behind| range(t, i, behind, words)),
        b'.' if i > 0 && t.is_digit(i - 1) => month(t, i, words),
        _ => None,
    });
    closed.or(days)
}

/// The text with every change that `change` finds at one of its bytes; nothing when it finds
/// none.
fn rewrite(t: Text, change: impl Fn(usize) -> Option<Change>) -> Option<String> {
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    while i < t.len() {
        let change = change(i);
        i += 1;
        if let Some(change) = change.filter(|change| change.begin >= copied) {
            out.push_str(t.str(copied, change.begin));
            out.push_str(&change.written);
            copied = change.end;
            i = i.max(copied);
        }
    }
    (copied > 0).then(|| out + t.str(copied, t.len()))
}

/// The dash at `dash`, which ends at `behind`, with what it joins.
fn range(t: Text, dash: usize, behind: usize, words: &RangeWords) -> Option<Change> {
    // (two blanks: a screen reader puts one for a sign it leaves out)
    let blanks = |end: usize| (1..=2).take_while(|k| end >= *k && t.at(end - k) == b' ').count();
    let left_end = dash - blanks(dash);
    let begin = if t.is_item_end(behind) { behind } else { t.skip_spaces(behind) };
    if !t.is_digit(begin) || left_end == 0 {
        return None;
    }
    let (before, after) = (left_end < dash, begin > behind);
    // (an em dash written on to both stays the mark between two parts of a sentence)
    let glued = !before && !t.has(dash, "\u{2014}");
    if before == after
        && let Some(written) = nouns(t, left_end, begin, glued, words)
    {
        return Some(Change { begin: left_end, end: begin, written });
    }
    // (između 8.00 - 16.00: the preposition asks for its own word)
    let word = joined_by(t, left_end, words);
    if before == after
        && let Some(change) = hours(t, left_end, begin, words, word)
    {
        return Some(change);
    }
    let long = t.at(dash) != b'-';
    // (13:30h - 15:45: the rules know the hours with their sign only where both have it)
    let signed = t.at(left_end - 1) == b'h';
    let mut change = left_end;
    let written = if (before || after) && (long || before && after) && dates(t, left_end, begin)
        || before && after && times(t, left_end, begin, words)
    {
        match word {
            Some(word) => format!(" {word} "),
            None if signed => " do ".to_owned(),
            None => JOINED.to_owned(),
        }
    } else if before == after {
        // Any number of blanks before the dash; one written on to the second number alone is
        // its minus (od 5° - 10°)
        change = t.blanks_begin(left_end);
        let unit = words.declines_units && !t.is_digit(change - 1);
        match counted(t, change, begin, words)? {
            // (od 100 € - 200 €: no rule joins prices)
            (word, true) => format!(" {} ", if word.is_empty() { "do" } else { word }),
            (word, _) if before && (unit || word.is_empty()) => JOINED.to_owned(),
            (word, _) if unit || word.is_empty() => return None,
            (word, _) => format!(" {word} "),
        }
    } else {
        return None;
    };
    Some(Change { begin: change, end: begin, written })
}

/// What stands for the dash between two numbers with their nouns, both months or both spans of
/// time: 1. lipnja–31. kolovoza, 6 mjeseci–2 godine. Written on to both it hid the second
/// number, which was taken for the rest of a word: trideset jedan. kolovoza (ISSUES.md I-279).
/// Behind *od* and *između* it is their word: od 1. lipnja – 31. kolovoza.
fn nouns(t: Text, left_end: usize, begin: usize, glued: bool, words: &RangeWords) -> Option<String> {
    #[rustfmt::skip]
    const TIMES: [&str; 18] = [
        "sekund", "minut", "sat", "dan", "dn", "tjed", "nedjelj", "nedelj", "sedmic", "mjesec", "mesec", "godin", "noć",
        "ur", "let", "teden", "tedn", "noč",
    ];
    // (1. lipnja 2024.–31. kolovoza 2025.)
    let year_end = left_end - usize::from(t.at(left_end - 1) == b'.');
    let year = t.digits_begin_near(year_end);
    let dated = year < year_end && is_year(t.str(year, year_end));
    let noun = t.prev_word(if dated { year } else { left_end });
    let number_end = noun.ahead - usize::from(noun.ahead > 0 && t.at(noun.ahead - 1) == b'.');
    let right_end = t.digits_end(begin);
    let next = t.next_word(right_end + usize::from(t.at(right_end) == b'.'));
    let numbered = number_end > 0 && t.is_digit(number_end - 1) && next.begin > right_end && next.lowercase;
    if !numbered || noun.capital {
        return None;
    }
    let (first, second) = (t.str(t.digits_begin_near(number_end), number_end), t.str(begin, right_end));
    let (left, right) = (latin(&noun.word), latin(next.word));
    let months = (words.names_month)(&left) && (words.names_month)(&right);
    let time = |word: &str| TIMES.iter().position(|stem| word.starts_with(stem));
    // (više od 30 godina - 1984. godine, u trajanju od 7 dana - 5 dana prije: two parts of a sentence)
    let rises =
        is_year(first) == is_year(second) && (time(&left) != time(&right) || group_value(first) < group_value(second));
    if !(months || !dated && time(&left).is_some() && time(&right).is_some() && rises) {
        return None;
    }
    let governor = latin(&t.prev_word(t.digits_begin_near(number_end)).word).to_lowercase();
    match words.between.iter().find(|(known, _)| *known == governor) {
        Some((_, "")) => Some(" do ".to_owned()),
        Some((_, word)) => Some(format!(" {word} ")),
        None => glued.then(|| format!(" {JOINED} ")),
    }
}

/// The word that joins two hours, times or dates behind a preposition that has one of its
/// own, where the first ends at `end`: između 8.00 - 16.00 is između 8.00 i 16.00.
fn joined_by(t: Text, end: usize, words: &RangeWords) -> Option<&'static str> {
    let mut begin = end;
    while begin > 0
        && end - begin < 24
        && (matches!(t.at(begin - 1), b'0'..=b'9' | b'.' | b':' | b' ')
            || t.at(begin - 1) == b'h' && begin > 1 && t.is_digit(begin - 2))
    {
        begin -= 1;
    }
    let governor = latin(&t.prev_word(begin).word).to_lowercase();
    words.between.iter().find(|(known, word)| *known == governor && !word.is_empty()).map(|&(_, word)| word)
}

/// Whether the number that begins at `begin` is the rest of something longer: a word, a
/// number, a date or another range.
fn is_rest(t: Text, begin: usize) -> bool {
    t.is_written_on(begin) || begin > 0 && b".,:/-+".contains(&t.at(begin - 1)) || is_behind_dash(t, begin)
}

/// Whether a dash between numbers stands before `begin`, with or without a blank.
fn is_behind_dash(t: Text, begin: usize) -> bool {
    let end = begin - usize::from(begin > 0 && t.at(begin - 1) == b' ');
    let dash = (1..=3).find(|&n| end > n && t.behind_dash(end - n) == Some(end)).map(|n| end - n);
    dash.is_some_and(|dash| {
        let before = dash - usize::from(t.at(dash - 1) == b' ');
        before > 0 && (t.is_digit(before - 1) || t.at(before - 1) == b'.')
    })
}

/// Whether what ends at `end` goes on: another digit behind a sign, or a dash and a number.
fn goes_on(t: Text, end: usize) -> bool {
    if matches!(t.at(end), b'.' | b',' | b':' | b'/') && t.is_digit(end + 1) {
        return true;
    }
    let dash = end + usize::from(t.at(end) == b'.');
    let dash = dash + usize::from(t.at(dash) == b' ');
    t.behind_dash(dash).is_some_and(|next| t.is_digit(next + usize::from(t.at(next) == b' ')))
}

/// Two hours of which one has a zero before it, with a word of time beside them: Radno
/// vrijeme: 08-16, 22-06h; and 00-24, which is nothing else. Until 2026-12-28 they were
/// read digit by digit, nula osam-šesnaest.
fn hours(t: Text, left_end: usize, begin: usize, words: &RangeWords, word: Option<&'static str>) -> Option<Change> {
    let (left_begin, end) = (t.digits_begin_near(left_end), t.digits_end(begin));
    let (left, right) = (t.str(left_begin, left_end), t.str(begin, end));
    let is_hour = |hour: &str| hour.len() == 2 && group_value(hour) <= 24;
    let padded = left.starts_with('0') || right.starts_with('0');
    if !(is_hour(left) && is_hour(right) && padded) || left == right || is_rest(t, left_begin) || goes_on(t, end) {
        return None;
    }
    let letters = latin(t.letters_at(end));
    let next = t.next_word(end);
    // (od 05-06. ožujka: days)
    if t.at(end) == b'.' && t.next_word(end + 1).lowercase || !["", "h", "č"].contains(&letters.as_str()) {
        return None;
    }
    let told = (left, right) == ("00", "24")
        || next.lowercase && words.after_time.contains(&latin(next.word).as_str())
        || t.behind_time_word(left_begin, |word| (words.is_time)(&word.to_lowercase()));
    let word = word.unwrap_or("do");
    let written = || format!("{} {word} {}", strip_zeros(left), strip_zeros(right));
    told.then(|| Change { begin: left_begin, end, written: written() })
}

/// Whether two dates stand before `left_end` and at `begin`, the second the later one, also
/// in the next year: 20. 12. - 10. 1. 2025.
fn dates(t: Text, left_end: usize, begin: usize) -> bool {
    let value = |group: &str| group_value(group);
    let date_at = |pos: usize| {
        t.parse_date(pos)
            .map(|(end, groups)| (end, (Some(value(groups[2])), value(groups[1]), value(groups[0]))))
            .or_else(|| {
                let date = t.parse_day_month(pos)?;
                let (day, month) = (t.str(pos, date.day_end), t.str(date.month, date.month_end));
                Some((date.month_end, (None, value(month), value(day))))
            })
    };
    let Some((right_end, (right_year, right_month, right_day))) = date_at(begin) else { return false };
    let length = (0..left_end).rev().take(14).take_while(|&k| matches!(t.at(k), b'0'..=b'9' | b'.' | b' ')).count();
    let left =
        (left_end - length..left_end).filter(|&k| t.is_digit(k) && (k == 0 || !t.is_digit(k - 1))).find_map(|k| {
            date_at(k)
                .filter(|(end, _)| t.at(*end) == b'.' && end + 1 == left_end || *end == left_end)
                .map(|(_, date)| (k, date))
        });
    let Some((left_begin, (left_year, left_month, left_day))) = left else { return false };
    let later = match (left_year, right_year) {
        (Some(left), Some(right)) if left != right => right > left,
        // (20. 12. - 10. 1.)
        (None, _) if left_month >= right_month + 6 => true,
        _ => (right_month, right_day) > (left_month, left_day),
    };
    later && !is_rest(t, left_begin) && !goes_on(t, right_end)
}

/// Whether two clock times stand before `left_end` and at `begin`, with a word of time beside
/// them: Radno vrijeme: 8.00 - 16.00, 8:00 - 16:00, 8h - 16h. Without one they are two items,
/// 8:30 - 16:00, but for colons between round minutes and an en dash, 9:00 – 11:30.
fn times(t: Text, left_end: usize, begin: usize, words: &RangeWords) -> bool {
    // (8.00h, 8h)
    let hour_sign = t.at(left_end - 1) == b'h';
    let digits = left_end - usize::from(hour_sign);
    let last = t.digits_begin_near(digits);
    let minutes = last > 0 && matches!(t.at(last - 1), b'.' | b':') && digits - last == 2;
    let left_begin = if minutes { t.digits_begin_near(last - 1) } else { last };
    // The hour, the minutes, whether a colon stands between them, and the end
    let time_at = |pos: usize| {
        let hours_end = t.digits_end(pos);
        let hours = group_value(t.str(pos, hours_end));
        let end = t.digits_end(hours_end + 1);
        if !(1..=2).contains(&(hours_end - pos)) || hours > 24 {
            return None;
        }
        if matches!(t.at(hours_end), b'.' | b':') && end == hours_end + 3 {
            let minutes = group_value(t.str(hours_end + 1, end));
            return (minutes < 60).then_some((hours, Some(minutes), t.at(hours_end) == b':', end));
        }
        Some((hours, None, false, hours_end))
    };
    let (Some((left_hour, left_minutes, left_colon, _)), Some((hour, right_minutes, colon, end))) =
        (time_at(left_begin), time_at(begin))
    else {
        return false;
    };
    let sign = usize::from(t.letters_at(end) == "h");
    if left_minutes.is_none() && !hour_sign
        || is_rest(t, left_begin)
        || goes_on(t, end + sign)
        || t.behind_score(left_begin)
    {
        return false;
    }
    let next = t.next_word(end);
    let round = [left_minutes, right_minutes].iter().all(|minutes| minutes.is_none_or(|minutes| minutes % 5 == 0));
    let told = sign > 0
        || next.lowercase && words.after_time.contains(&latin(next.word).as_str())
        || t.behind_time_word(left_begin, |word| (words.is_time)(&word.to_lowercase()));
    // (9:00 – 11:30 in a programme)
    let long = t.at(t.blanks_begin(begin) - 1) != b'-';
    round && (told || long && left_colon && colon && (hour, right_minutes) > (left_hour, left_minutes))
}

/// The word that joins two numbers behind a preposition of a range, before `left_end` and at
/// `begin`, the second the greater, and whether they are prices: od 100 - 200 eura, od 1.000 -
/// 2.000, od 10 % - 20 %, od 100 € - 200 €.
fn counted(t: Text, left_end: usize, begin: usize, words: &RangeWords) -> Option<(&'static str, bool)> {
    const SIGNS: [&str; 5] = ["°C", "°", "%", "€", "$"];
    let sign = SIGNS.iter().find(|sign| t.has_before(left_end, sign)).copied().unwrap_or("");
    let number_end = t.blanks_begin(left_end - sign.len());
    let is_part = |k: usize| matches!(t.at(k), b'0'..=b'9' | b'.' | b',');
    let mut left_begin = number_end - (0..number_end).rev().take(16).take_while(|&k| is_part(k)).count();
    // (od 100 000 - 200 000)
    while t.digits_end(left_begin) == left_begin + 3 && left_begin > 1 && t.at(left_begin - 1) == b' ' {
        let group = t.digits_begin_near(left_begin - 1);
        if !(1..=3).contains(&(left_begin - 1 - group)) {
            break;
        }
        left_begin = group;
    }
    let mut end = begin + (begin..t.len()).take(16).take_while(|&k| is_part(k)).count();
    while t.at(end) == b' ' && t.digits_end(end + 1) == end + 4 && end - begin <= 16 {
        end += 4;
    }
    end -= usize::from(matches!(t.at(end - 1), b'.' | b','));
    let value = |number: &str| {
        let number = number.replace(' ', "");
        let mut groups = number.split('.').skip(1).peekable();
        let thousands =
            groups.peek().is_some() && groups.all(|group| group.split(',').next().is_some_and(|g| g.len() == 3));
        let number = if thousands { number.replace('.', "") } else { number };
        number.replace(',', ".").parse::<f64>().ok()
    };
    let (left, right) = (value(t.str(left_begin, number_end))?, value(t.str(begin, end))?);
    let governor = latin(&t.prev_word(left_begin).word).to_lowercase();
    let whole = t.is_digit(left_begin) && t.is_digit(number_end - 1) && !matches!(t.at(end), b':' | b'/');
    if !whole || left >= right || goes_on(t, end) {
        return None;
    }
    // (Popust od 20% - 49,99 €: a price behind a share is no range)
    if !sign.is_empty() && !t.has(t.skip_spaces(end), sign) {
        return None;
    }
    let price = ["€", "$"].contains(&sign);
    words.between.iter().find(|(preposition, _)| *preposition == governor).map(|&(_, word)| (word, price))
}

/// A scale whose colon stands at `colon`: 1:25 000, 1:25.000. The first two digits look like
/// the minutes of a clock time, and until 2026-12-28 they were (jedan, dvadeset pet, nula nula
/// nula). With other digits than zeros (1:12 500) it needs a word: karta, mjerilo.
fn scale(t: Text, colon: usize) -> Option<Change> {
    // (1:25 000 - 1:50 000: both are scales)
    let written_on = |begin: usize| t.is_written_on(begin) || begin > 0 && b".,:/-+".contains(&t.at(begin - 1));
    let begin = colon.checked_sub(1).filter(|&begin| t.at(begin) == b'1' && !written_on(begin))?;
    if begin > 0 && t.is_digit(begin - 1) {
        return None;
    }
    let first_end = t.digits_end(colon + 1);
    if first_end - colon != 3 || t.at(colon + 1) == b'0' {
        return None;
    }
    let mut joined = t.str(colon, first_end).to_owned();
    let mut end = first_end;
    let mark = t.at(end);
    let mut zeros = true;
    while end - first_end < 12 && matches!(mark, b' ' | b'.') && t.at(end) == mark && t.digits_end(end + 1) == end + 4 {
        let group = t.str(end + 1, end + 4);
        zeros &= group == "000";
        joined += group;
        end += 4;
    }
    if end == first_end || t.after_digit_goes_on(end) || !(zeros || is_behind_map(t, begin)) {
        return None;
    }
    Some(Change { begin: colon, end, written: joined })
}

/// The zero at `begin`, which is left out where it begins the day before a month: 05. siječnja
/// 2026., od 01. do 05. svibnja, 01.-05. svibnja. Clocks and programs write the day so (%d of
/// strftime, the dates of glibc in Croatian and Serbian). Until 2026-12-29 it was read digit by
/// digit and its period ended the sentence: nula pet. siječnja (ISSUES.md I-276).
fn day(t: Text, begin: usize, words: &RangeWords) -> Option<Change> {
    const LINKS: [&str; 6] = ["do", "i", "ili", "te", "in", "ali"];
    // (not the rest of a number: 1:05., 2024/05.)
    if begin > 0 && (t.is_digit(begin - 1) || t.after_letter(begin) || b".,:/+".contains(&t.at(begin - 1))) {
        return None;
    }
    let mut pos = begin;
    for _ in 0..4 {
        let end = t.digits_end(pos);
        if !(1..=2).contains(&(end - pos)) || !(1..=31).contains(&group_value(t.str(pos, end))) {
            return None;
        }
        let dotted = t.at(end) == b'.';
        let after = end + usize::from(dotted);
        let next = t.next_word(after);
        let name = latin(&next.word.to_lowercase());
        let year = t.is_before_year(next.end);
        let short = words.short_months.contains(&name.as_str());
        let of_month = if next.lowercase {
            (words.names_month)(&name) || short && year
        } else {
            // (the capital of a month that is no name; 05. Maja Horvat is the fifth of a list)
            month(t, end, words).is_some() || year && ((words.names_month)(&name) || short)
        };
        if dotted && of_month {
            return (end - begin >= 2).then(|| Change { begin, end: begin + 1, written: String::new() });
        }
        // Another day of the same month stands between
        pos = if let Some(stop) = t.behind_dash(t.skip_spaces(after)) {
            t.skip_spaces(stop)
        } else if dotted && t.at(after) == b',' {
            t.skip_spaces(after + 1)
        } else if dotted && next.begin > after && LINKS.contains(&name.as_str()) {
            t.skip_spaces(next.end)
        } else {
            return None;
        };
    }
    None
}

/// The zero at `begin`, which is left out where it begins an hour before the word of time:
/// 08 sati, 08h, od 08 do 16 sati, as the hours of a range are (08-16 sati). It was nula osam
/// sati (ISSUES.md I-280).
fn hour(t: Text, begin: usize, words: &RangeWords) -> Option<Change> {
    // (asked first: a long row of zeros is one number)
    if is_rest(t, begin) {
        return None;
    }
    let mut end = t.digits_end(begin);
    if end != begin + 2 {
        return None;
    }
    for _ in 0..2 {
        // (ob 08. uri)
        let next = t.next_word(end + usize::from(t.at(end) == b'.' && t.at(end + 1) == b' '));
        let name = latin(&next.word.to_lowercase());
        if words.after_time.contains(&name.as_str()) {
            return Some(Change { begin, end: begin + 1, written: String::new() });
        }
        if next.begin == end || !["do", "i", "in", "ali", "ili"].contains(&name.as_str()) {
            return None;
        }
        let number = t.skip_spaces(next.end);
        end = t.digits_end(number);
        if !(1..=2).contains(&(end - number)) {
            return None;
        }
    }
    None
}

/// A month with a capital behind the day whose period stands at `period`, in small letters:
/// 12. TRAVNJA 2024., 7. Listopada 2026. The rules know a date by its small letter, as the
/// orthographies write it, and before a capital the period ended the sentence (dvanaest.
/// TRAVNJA). A month that is a name too needs a year behind it, or capitals throughout: 5. Maja
/// 2024., not 1. Marta Horvat.
fn month(t: Text, period: usize, words: &RangeWords) -> Option<Change> {
    const NAMES: [&str; 9] = ["marta", "maja", "juna", "jula", "avgusta", "augusta", "aprila", "junija", "julija"];
    let day = t.str(t.digits_begin_near(period), period);
    let next = t.next_word(period + 1);
    if !(1..=2).contains(&day.len()) || !(1..=31).contains(&group_value(day)) || next.lowercase || next.word.len() > 40
    {
        return None;
    }
    let written = next.word.to_lowercase();
    let name = latin(&written);
    if !(words.is_month)(&name) {
        return None;
    }
    let capitals = |word: &str| word.chars().count() > 1 && word.chars().all(char::is_uppercase);
    let behind = t.next_word(next.end);
    let year = t.digits_end(behind.begin) == behind.begin + 4;
    let title = next.word.chars().skip(1).all(char::is_lowercase);
    let surname = behind.word.chars().count() > 2 && capitals(behind.word);
    if !(title || capitals(next.word)) || NAMES.contains(&name.as_str()) && !year && (title || surname) {
        return None;
    }
    // OD 1. DO 5. TRAVNJA: the word between the two days too
    let link = t.prev_word(t.digits_begin_near(period));
    let joined = link.end > link.begin
        && ["DO", "I", "ILI", "IN", "ALI", "ДО", "И", "ИЛИ"].contains(&t.str(link.begin, link.end))
        && t.at(link.ahead.wrapping_sub(1)) == b'.'
        && t.is_digit(link.ahead.wrapping_sub(2));
    let begin = if joined { link.begin } else { next.begin };
    let between = if joined { t.str(begin, next.begin).to_lowercase() } else { String::new() };
    Some(Change { begin, end: next.end, written: between + &written })
}

/// Whether one of the three words before `begin` is of a map or its scale.
fn is_behind_map(t: Text, begin: usize) -> bool {
    const MAPS: [&str; 10] =
        ["mjeril", "meril", "razmjer", "razmer", "kart", "zemljevid", "zemljovid", "nacrt", "načrt", "atlas"];
    let mut word = t.prev_word(begin);
    for _ in 0..3 {
        let name = latin(&word.word).to_lowercase();
        if MAPS.iter().any(|stem| name.starts_with(stem)) {
            return true;
        }
        let mark = name.is_empty() && word.end > 0 && matches!(t.at(word.end - 1), b':' | b'(');
        if name.is_empty() && !mark {
            return false;
        }
        word = t.prev_word(if mark { word.end - 1 } else { word.begin });
    }
    false
}

#[cfg(test)]
mod tests {
    use crate::language::Language::{self, Croatian, Slovenian};
    use crate::text::marks::MINOR_BREAK_MARK;
    use crate::text::numbers::NumberReader;

    fn check(language: Language, cases: &[(&str, &str)]) {
        for (text, words) in cases {
            let pause = MINOR_BREAK_MARK.to_string();
            assert_eq!(NumberReader::new(language).convert_numbers(text).replace(&pause, "|"), *words, "{text}");
        }
    }

    /// Any number of blanks before the dash, one unit or price on both numbers, and the word
    /// of the preposition (ISSUES.md I-262).
    #[test]
    fn a_dash_with_blanks_joins_only_what_is_a_range() {
        check(
            Croatian,
            &[
                ("od 100  - 200 eura", "od sto do dvjesto eura"),
                ("od 100 -  200 eura", "od sto do dvjesto eura"),
                ("od 100  -  200 eura", "od sto do dvjesto eura"),
                ("8.00  -  16.00 sati", "osam | nula nula do šesnaest | nula nula sati"),
                ("15. 3.  - 20. 3.", "petnaestog | trećeg do dvadesetog | trećeg."),
                // The price in another item
                ("stupac 100 -   200 eura", "stupac sto -   dvjesto eura"),
                ("od 5  - 10", "od pet do deset"),
                ("Popust od 20% - 49,99 €", "Popust od dvadeset posto - četrdeset devet zarez devedeset devet eura"),
                ("od 100 € - 200 €", "od sto eura do dvjesto eura"),
                ("od 100€-200€", "od sto eura do dvjesto eura"),
                ("između 100 € - 200 €", "između sto eura i dvjesto eura"),
                ("između 08 - 10 sati", "između osam i deset sati"),
                ("između 8.00 - 16.00", "između osam | nula nula i šesnaest | nula nula"),
                ("između 8.00 i 16.00", "između osam | nula nula i šesnaest | nula nula"),
                ("između 1.20 i 1.40 eura", "između jedan | dvadeset i jedan\u{2024}četrdeset eura"),
                ("15. III. - 20. III.", "petnaestog | trećeg do dvadesetog | trećeg."),
                ("1:25 000 - 1:50 000", "jedan:dvadeset pet tisuća - jedan:pedeset tisuća"),
            ],
        );
        check(
            Slovenian,
            &[
                ("od 100  - 200 evrov", "od sto do dvesto evrov"),
                ("med 100 € - 200 €", "med sto evri in dvesto evrov"),
                ("med 08 - 10 uro", "med osem in deset uro"),
                // July is a name too
                ("1. Julija Novak, 2. Maja Kos", "ena. Julija Novak, dve. Maja Kos"),
                ("1. Julija 2026", "prvega julija dva tisoč šestindvajset"),
            ],
        );
    }

    /// A month in capitals leaves a line in capitals what it is (ISSUES.md I-263).
    #[test]
    fn a_month_in_capitals_does_not_change_the_words_around_it() {
        check(
            Croatian,
            &[
                ("KONCERT 7. LISTOPADA U 20", "KONCERT sedmog listopada U dvadeset"),
                ("ISPIT 12. TRAVNJA OD 9", "ISPIT dvanaestog travnja OD devet"),
                ("JESTE LI VI GLASOVALI 5. SVIBNJA?", "JESTE LI VI GLASOVALI petog svibnja?"),
                ("PRILOG I DODATAK, 12. TRAVNJA", "PRILOG I DODATAK, dvanaestog travnja"),
                // The sentence behind it says nothing about it, nor one word of the dictionary
                ("JESTE LI VI SPREMNI? Prijavite se danas.", "JESTE LI VI SPREMNI? Prijavite se danas."),
                ("JESTE LI VI Okej?", "JESTE LI VI Okej?"),
                ("DODATAK I ISPRAVAK. Tekst zakona", "DODATAK I ISPRAVAK. Tekst zakona"),
                ("Karlo VI. Habsburški", "Karlo šesti Habsburški"),
            ],
        );
    }
}
