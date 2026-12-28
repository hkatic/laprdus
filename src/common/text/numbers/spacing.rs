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
//! | `1:25 000`, `1:25.000` | `1:25000` | a scale, no clock time |
//! | `12. TRAVNJA 2024.` | `12. travnja 2024.` | a month behind its day |
//!
//! Everywhere else a dash with blanks stays the dash between two parts of a sentence.

use super::scan::{Text, group_value, latin, strip_zeros};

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
    let mut out = String::new();
    let mut copied = 0;
    let mut i = 0;
    while i < t.len() {
        let change = match t.at(i) {
            b':' => scale(t, i),
            b'-' | 0xE2 => t.behind_dash(i).and_then(|behind| range(t, i, behind, words)),
            b'.' if i > 0 && t.is_digit(i - 1) => month(t, i, words),
            _ => None,
        };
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
    let blank_at = |pos: usize| usize::from(t.at(pos) == b' ');
    let left_end = dash - blank_at(dash.wrapping_sub(1));
    let begin = behind + blank_at(behind);
    if !t.is_digit(begin) || left_end == 0 {
        return None;
    }
    let (before, after) = (left_end < dash, begin > behind);
    if before == after
        && let Some(change) = hours(t, left_end, begin, words)
    {
        return Some(change);
    }
    let long = t.at(dash) != b'-';
    // (13:30h - 15:45: the rules know the hours with their sign only where both have it)
    let signed = t.at(left_end - 1) == b'h';
    let written = if before && after && signed && times(t, left_end, begin, words) {
        " do ".to_owned()
    } else if (before || after) && (long || before && after) && dates(t, left_end, begin)
        || before && after && times(t, left_end, begin, words)
    {
        JOINED.to_owned()
    } else if before == after {
        let unit = words.declines_units && !t.is_digit(left_end - 1);
        match counted(t, left_end, begin, words)? {
            word if before && (unit || word.is_empty()) => JOINED.to_owned(),
            word if unit || word.is_empty() => return None,
            word => format!(" {word} "),
        }
    } else {
        return None;
    };
    Some(Change { begin: left_end, end: begin, written })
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
fn hours(t: Text, left_end: usize, begin: usize, words: &RangeWords) -> Option<Change> {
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
    told.then(|| Change { begin: left_begin, end, written: format!("{} do {}", strip_zeros(left), strip_zeros(right)) })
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
/// `begin`, the second the greater: od 100 - 200 eura, od 1.000 - 2.000, od 10 % - 20 %.
fn counted(t: Text, left_end: usize, begin: usize, words: &RangeWords) -> Option<&'static str> {
    const SIGNS: [&str; 5] = ["°C", "°", "%", "€", "$"];
    let sign = SIGNS.iter().find(|sign| t.has_before(left_end, sign)).map_or(0, |sign| sign.len());
    let number_end = t.blanks_begin(left_end - sign);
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
    words.between.iter().find(|(preposition, _)| *preposition == governor).map(|&(_, word)| word)
}

/// A scale whose colon stands at `colon`: 1:25 000, 1:25.000. The first two digits look like
/// the minutes of a clock time, and until 2026-12-28 they were (jedan, dvadeset pet, nula nula
/// nula). With other digits than zeros (1:12 500) it needs a word: karta, mjerilo.
fn scale(t: Text, colon: usize) -> Option<Change> {
    let begin = colon.checked_sub(1).filter(|&begin| t.at(begin) == b'1' && !is_rest(t, begin))?;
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

/// A month with a capital behind the day whose period stands at `period`, in small letters:
/// 12. TRAVNJA 2024., 7. Listopada 2026. The rules know a date by its small letter, as the
/// orthographies write it, and before a capital the period ended the sentence (dvanaest.
/// TRAVNJA). A month that is a name too needs a year behind it, or capitals throughout: 5. Maja
/// 2024., not 1. Marta Horvat.
fn month(t: Text, period: usize, words: &RangeWords) -> Option<Change> {
    const NAMES: [&str; 8] = ["marta", "maja", "juna", "jula", "avgusta", "augusta", "aprila", "junija"];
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
