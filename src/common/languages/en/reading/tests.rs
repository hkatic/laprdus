//! How the numbers of a text are read in each locale. The expected words
//! are what the sources named in the modules describe; `|` is a short pause
//! and `^` stands before a letter said by its name.

use super::*;

const US: Accent = Accent::Us;
const GB: Accent = Accent::Gb;
const AU: Accent = Accent::Au;

fn said(text: &str, accent: Accent) -> String {
    read(text, false, accent).replace(PAUSE, "|").replace(LETTER, "^")
}

/// Rows of (text, American, British and Australian).
fn check(rows: &[(&str, &str, &str)]) {
    for &(text, us, other) in rows {
        assert_eq!(said(text, US), us, "en-US: {text}");
        assert_eq!(said(text, GB), other, "en-GB: {text}");
        assert_eq!(said(text, AU), other, "en-AU: {text}");
    }
}

/// Rows of a text and its words, the same in the three locales.
fn all(rows: &[(&str, &str)]) {
    for &(text, words) in rows {
        for accent in [US, GB, AU] {
            assert_eq!(said(text, accent), words, "{accent:?}: {text}");
        }
    }
}

#[test]
fn numbers_in_a_text() {
    all(&[
        ("I have 3 cats.", "I have three cats."),
        ("pi is 3.14", "pi is three point one four"),
        ("the 1st, 2nd, 3rd and 4th", "the first, second, third and fourth"),
        ("the 21st of May", "the twenty first of May"),
        ("on the 11th", "on the eleventh"),
        ("the 2st", "the two st"),
        ("version 1.2.3", "version one point two point three"),
        ("HTML5Parser and IPv6", "HTML5Parser and IPv6"),
        ("-5", "minus five"),
        ("it is -3 outside", "it is minus three outside"),
        ("1/2 cup", "one half cup"),
        ("3/4", "three quarters"),
        ("5/8", "five/eight"),
        ("1000000", "one million"),
        ("10-20", "ten to twenty"),
        ("pages 10–20", "pages ten to twenty"),
        ("20-10", "twenty-ten"),
    ]);
    check(&[
        (
            "1,234,567 people",
            "one million two hundred thirty four thousand five hundred sixty seven people",
            "one million two hundred and thirty four thousand five hundred and sixty seven people",
        ),
        ("105 days", "one hundred five days", "one hundred and five days"),
        (
            "250 300 4000",
            "two hundred fifty three hundred four thousand",
            "two hundred and fifty three hundred four thousand",
        ),
    ]);
    // The setting "digit by digit" reads every number so
    assert_eq!(read("call 911 now", true, US), "call nine one one now");
    assert_eq!(read("on 03/04/2027", true, GB), "on zero three/zero four/two zero two seven");
}

/// The code of an error is dictated (ISSUES.md I-179)
#[test]
fn a_hexadecimal_number_is_read_digit_by_digit() {
    all(&[
        ("Error 0x80070005.", "Error zero ^x eight zero zero seven zero zero zero five."),
        ("(0xC0a5)", "(zero ^x ^C zero ^a five)"),
    ]);
    assert!(read("Error 0x80070005", true, US).ends_with("eight zero zero seven zero zero zero five"));
    // One digit may be a product, and a longer word is no number
    assert!(!said("0x5", US).contains('^') && !said("0x80zz", US).contains('^'));
}

#[test]
fn every_ordinal_from_the_first_to_the_thousandth() {
    for n in 1..=1000 {
        let digits = n.to_string();
        let right = ordinal_suffix(&digits);
        for accent in [US, GB, AU] {
            assert_eq!(said(&format!("{digits}{right}"), accent), ordinal(&digits, accent), "{digits}{right}");
            assert_eq!(said(&format!("{digits}{}", right.to_uppercase()), accent), ordinal(&digits, accent));
        }
        // An ending that is not the number's makes no ordinal: the number,
        // then the letters
        for wrong in ["st", "nd", "rd", "th"].into_iter().filter(|&suffix| suffix != right) {
            assert_eq!(said(&format!("{digits}{wrong}"), US), format!("{} {wrong}", cardinal(&digits, US)), "{digits}");
        }
    }
    all(&[("the 1,000th time", "the one thousandth time"), ("11th 12th 13th", "eleventh twelfth thirteenth")]);
    check(&[("the 101st", "the one hundred first", "the one hundred and first")]);
}

#[test]
fn a_date_in_figures_is_read_in_the_locales_order() {
    check(&[
        ("03/04/2027", "March fourth| twenty twenty seven", "the third of April| twenty twenty seven"),
        ("3/4/27", "March fourth| twenty seven", "the third of April| twenty seven"),
        ("03.04.2027", "March fourth| twenty twenty seven", "the third of April| twenty twenty seven"),
        ("03-04-2027", "March fourth| twenty twenty seven", "the third of April| twenty twenty seven"),
        ("12/25/2026", "December twenty fifth| twenty twenty six", "twelve/twenty five/two thousand and twenty six"),
        // What is no date in the locale's order is not read in the other
        // order: the figures stay figures
        ("13/04/2027", "thirteen/zero four/two thousand twenty seven", "the thirteenth of April| twenty twenty seven"),
        ("04/13/2027", "April thirteenth| twenty twenty seven", "oh four/thirteen/two thousand and twenty seven"),
        // The 29th of February only in a leap year
        (
            "29/02/2028",
            "twenty nine/zero two/two thousand twenty eight",
            "the twenty ninth of February| twenty twenty eight",
        ),
        (
            "02/29/2028",
            "February twenty ninth| twenty twenty eight",
            "oh two/twenty nine/two thousand and twenty eight",
        ),
        (
            "29/02/2027",
            "twenty nine/zero two/two thousand twenty seven",
            "twenty nine/oh two/two thousand and twenty seven",
        ),
        (
            "02/29/2027",
            "zero two/twenty nine/two thousand twenty seven",
            "oh two/twenty nine/two thousand and twenty seven",
        ),
        (
            "31/04/2027",
            "thirty one/zero four/two thousand twenty seven",
            "thirty one/oh four/two thousand and twenty seven",
        ),
        // The ISO form is the same date everywhere, said in each locale's way
        ("2027-03-04", "March fourth| twenty twenty seven", "the fourth of March| twenty twenty seven"),
        (
            "2028-02-29",
            "February twenty ninth| twenty twenty eight",
            "the twenty ninth of February| twenty twenty eight",
        ),
        (
            "2027-03-04T10:30:00Z",
            "March fourth| twenty twenty seven| ten thirty",
            "the fourth of March| twenty twenty seven| ten thirty",
        ),
        (
            "on 3/4/2027 at 5pm",
            "on March fourth| twenty twenty seven at five ^p ^m",
            "on the third of April| twenty twenty seven at five ^p ^m",
        ),
    ]);
    // No date at all
    for text in ["2027-13-04", "2027-02-29", "2027-03-04T25:00", "00/00/2027", "1/2/3"] {
        for accent in [US, GB, AU] {
            let words = said(text, accent);
            assert!(!words.contains(" of ") && !words.contains("th|") && !words.contains("ary"), "{text}: {words}");
        }
    }
}

#[test]
fn a_date_with_its_month_written_out() {
    check(&[
        ("March 4, 2027", "March fourth| twenty twenty seven", "March the fourth| twenty twenty seven"),
        ("March 4th", "March fourth", "March the fourth"),
        ("Mar 4", "March fourth", "March the fourth"),
        ("Sept. 12, 2026", "September twelfth| twenty twenty six", "September the twelfth| twenty twenty six"),
    ]);
    all(&[
        ("4 March 2027", "the fourth of March| twenty twenty seven"),
        ("4th of March", "the fourth of March"),
        ("Monday, 7 December 2026.", "Monday, the seventh of December| twenty twenty six."),
        ("March 2027", "March twenty twenty seven"),
        ("May I have 4 May?", "May I have the fourth of May?"),
        // No such day, and an ending that is not the day's
        ("February 30", "February thirty"),
        ("March 4rd", "March four rd"),
        // A month in small letters is the verb
        ("it may 4 times", "it may four times"),
    ]);
}

#[test]
fn years_decades_and_what_names_instead_of_counting() {
    all(&[
        ("in 1999", "in nineteen ninety nine"),
        ("since 2010", "since twenty ten"),
        ("the 1990s", "the nineteen nineties"),
        ("the 2000s", "the two thousands"),
        ("1990-1995", "nineteen ninety to nineteen ninety five"),
        ("1990–95", "nineteen ninety to nineteen ninety five"),
        ("© 2026 Example", "© twenty twenty six Example"),
        ("12345678", "one two three four five six seven eight"),
        ("PIN 1234", "PIN one two three four"),
    ]);
    check(&[
        ("in 2005", "in two thousand five", "in two thousand and five"),
        // Without a word that makes it a year, a number is a number
        (
            "1999 files",
            "one thousand nine hundred ninety nine files",
            "one thousand nine hundred and ninety nine files",
        ),
        ("order 10042", "order one zero zero four two", "order one double oh four two"),
        ("007", "zero zero seven", "double oh seven"),
        ("Room 101", "Room one hundred one", "Room one hundred and one"),
    ]);
}

#[test]
fn times_of_day() {
    all(&[
        ("12:30", "twelve thirty"),
        ("9:05", "nine oh five"),
        ("9:18", "nine eighteen"),
        ("10:00", "ten o'clock"),
        ("12:00", "twelve o'clock"),
        ("14:00", "fourteen hundred"),
        ("16:05", "sixteen oh five"),
        ("08:30", "oh eight thirty"),
        ("00:30", "zero thirty"),
        ("00:00", "midnight"),
        ("10:00 am", "ten ^a ^m"),
        ("11:07 am", "eleven oh seven ^a ^m"),
        ("3:45 PM", "three forty five ^p ^m"),
        ("5pm", "five ^p ^m"),
        ("5 p.m. today", "five ^p ^m today"),
        ("4.30 p.m. today", "four thirty ^p ^m today"),
        // The sentence may end on the period of p.m.
        ("at 5 p.m.", "at five ^p ^m."),
        ("12:30:45", "twelve thirty and forty five seconds"),
        // No times: the figures stay
        ("12:75", "twelve:seventy five"),
        ("3:2", "three:two"),
        ("I am 5", "I am five"),
    ]);
    for text in ["25:00", "13:00 pm", "12:60"] {
        let words = said(text, US);
        assert!(!words.contains("hundred") && !words.contains("o'clock") && !words.contains('^'), "{text}: {words}");
    }
}

#[test]
fn amounts_of_money() {
    all(&[
        ("$5", "five dollars"),
        ("$1", "one dollar"),
        ("$5.99", "five dollars and ninety nine cents"),
        ("$0.99", "ninety nine cents"),
        ("$1.01", "one dollar and one cent"),
        ("$5.00", "five dollars"),
        ("-$5", "minus five dollars"),
        ("£3.50", "three pounds and fifty pence"),
        ("£0.01", "one penny"),
        ("£1", "one pound"),
        ("€20", "twenty euros"),
        ("¥500", "five hundred yen"),
        ("$5 million", "five million dollars"),
        ("$5.5m", "five point five million dollars"),
        ("A$10", "ten Australian dollars"),
        ("USD 20", "twenty US dollars"),
        ("20 USD", "twenty US dollars"),
        ("it costs $5.", "it costs five dollars."),
    ]);
    check(&[(
        "$1,234.56",
        "one thousand two hundred thirty four dollars and fifty six cents",
        "one thousand two hundred and thirty four dollars and fifty six cents",
    )]);
    // The British p, and the c of cents elsewhere
    assert_eq!(said("50p", GB), "fifty pence");
    assert_eq!(said("1p", GB), "one penny");
    assert_eq!(said("50p", US), "fifty p");
    assert_eq!(said("99c", US), "ninety nine cents");
    assert_eq!(said("99c", AU), "ninety nine cents");
}

#[test]
fn units_after_a_number() {
    all(&[
        ("5kg", "five kilograms"),
        ("1 kg", "one kilogram"),
        ("100 km/h", "one hundred kilometers per hour"),
        ("16 GB", "sixteen gigabytes"),
        ("20°C", "twenty degrees Celsius"),
        ("2.5 cm", "two point five centimeters"),
        // One letter is too many things to be a unit
        ("5g", "five g"),
    ]);
}

/// The figures a telephone number's words stand for, with its plus.
fn figures_of(words: &str) -> String {
    let mut out = String::new();
    let mut double = false;
    for word in words.split([' ', '|']).filter(|word| !word.is_empty()) {
        let figure = match word {
            "plus" => '+',
            "double" => {
                double = true;
                continue;
            }
            "zero" | "oh" => '0',
            "one" => '1',
            "two" => '2',
            "three" => '3',
            "four" => '4',
            "five" => '5',
            "six" => '6',
            "seven" => '7',
            "eight" => '8',
            "nine" => '9',
            "extension" => 'x',
            other => panic!("{other} in {words}"),
        };
        out.push(figure);
        if std::mem::take(&mut double) {
            out.push(figure);
        }
    }
    out
}

#[test]
fn a_telephone_number_is_said_figure_by_figure_in_its_groups() {
    // Numbers of the ranges kept free for fiction in each country
    check(&[
        (
            "(212) 555-0123",
            "two one two| five five five| zero one two three",
            "two one two| five five five| oh one two three",
        ),
        (
            "212-555-0123",
            "two one two| five five five| zero one two three",
            "two one two| five five five| oh one two three",
        ),
        (
            "212.555.0123",
            "two one two| five five five| zero one two three",
            "two one two| five five five| oh one two three",
        ),
        ("555-0123", "five five five| zero one two three", "five five five| oh one two three"),
        (
            "1-800-555-0199",
            "one| eight zero zero| five five five| zero one nine nine",
            "one| eight double oh| five five five| oh one double nine",
        ),
        (
            "+1 212 555 0123",
            "plus one| two one two| five five five| zero one two three",
            "plus one| two one two| five five five| oh one two three",
        ),
        (
            "+44 20 7946 0958",
            "plus four four| two zero| seven nine four six| zero nine five eight",
            "plus double four| two oh| seven nine four six| oh nine five eight",
        ),
        (
            "020 7946 0958",
            "zero two zero| seven nine four six| zero nine five eight",
            "oh two oh| seven nine four six| oh nine five eight",
        ),
        (
            "01632 960123",
            "zero one six three two| nine six zero one two three",
            "oh one six three two| nine six oh one two three",
        ),
        (
            "07700 900123",
            "zero seven seven zero zero| nine zero zero one two three",
            "oh double seven double oh| nine double oh one two three",
        ),
        (
            "07700900123",
            "zero seven seven zero zero nine zero zero one two three",
            "oh double seven double oh nine double oh one two three",
        ),
        (
            "(02) 5550 1234",
            "zero two| five five five zero| one two three four",
            "oh two| five five five oh| one two three four",
        ),
        (
            "0491 570 156",
            "zero four nine one| five seven zero| one five six",
            "oh four nine one| five seven oh| one five six",
        ),
        (
            "1800 160 401",
            "one eight zero zero| one six zero| four zero one",
            "one eight double oh| one six oh| four oh one",
        ),
        (
            "+61 2 5550 1234",
            "plus six one| two| five five five zero| one two three four",
            "plus six one| two| five five five oh| one two three four",
        ),
        // An extension
        (
            "(212) 555-0123 ext. 45",
            "two one two| five five five| zero one two three| extension four five",
            "two one two| five five five| oh one two three| extension four five",
        ),
        (
            "212-555-0123 x123",
            "two one two| five five five| zero one two three| extension one two three",
            "two one two| five five five| oh one two three| extension one two three",
        ),
        // After a word that announces a number
        ("Tel: 13 11 14", "Tel: one three| one one| one four", "Tel: one three| double one| one four"),
        ("call 911", "call nine one one", "call nine one one"),
        ("dial 999", "dial nine nine nine", "dial nine nine nine"),
        ("call 101", "call one zero one", "call one oh one"),
    ]);
    // The plus as the word a screen reader writes for it
    check(&[
        (
            "plus 44 20 7946 0958",
            "plus four four| two zero| seven nine four six| zero nine five eight",
            "plus double four| two oh| seven nine four six| oh nine five eight",
        ),
        ("two plus 2 is 4", "two plus two is four", "two plus two is four"),
    ]);
    assert_eq!(said("call 000", AU), "call triple zero");
    assert_eq!(said("call 000", US), "call zero zero zero");

    // Every figure and the plus are said, in their order, and nothing else
    for text in [
        "(212) 555-0123",
        "1-800-555-0199",
        "+1 212 555 0123",
        "+44 20 7946 0958",
        "+441632960123",
        "020 7946 0958",
        "01632 960123",
        "07700 900123",
        "(02) 5550 1234",
        "0491 570 156",
        "1800 160 401",
        "+61 2 5550 1234",
        "212-555-0123 x123",
        "0800 111 2222",
        "+61 400 000 000",
    ] {
        let written: String = text.chars().filter(|c| c.is_ascii_digit() || matches!(c, '+' | 'x')).collect();
        for accent in [US, GB, AU] {
            let words = said(text, accent);
            assert_eq!(figures_of(&words), written, "{accent:?}: {text}: {words}");
            // Never one large number
            assert!(!words.contains("hundred") && !words.contains("thousand") && !words.contains("million"), "{words}");
        }
    }
}

#[test]
fn what_is_no_telephone_number_stays_a_number() {
    all(&[
        ("call 100 people", "call one hundred people"),
        ("3.14", "three point one four"),
        ("10-20", "ten to twenty"),
        ("in 2027-2028", "in twenty twenty seven to twenty twenty eight"),
    ]);
    check(&[
        (
            "192.168.1.1",
            "one hundred ninety two point one hundred sixty eight point one point one",
            "one hundred and ninety two point one hundred and sixty eight point one point one",
        ),
        (
            "555 1234 items",
            "five hundred fifty five one thousand two hundred thirty four items",
            "five hundred and fifty five one thousand two hundred and thirty four items",
        ),
    ]);
}

/// English text that came through NVDA: where the screen reader has neither
/// named nor dropped a symbol, the text that reaches the engine is read as
/// the written one is (`tests/nvda/english_text.tsv`, whose third column the
/// add-on's test checks).
#[test]
fn text_that_came_through_a_screen_reader_is_read_as_written() {
    let table = include_str!("../../../../../tests/nvda/english_text.tsv");
    let mut same = 0;
    for line in table.lines().filter(|line| !line.is_empty() && !line.starts_with('#')) {
        let fields: Vec<&str> = line.split('\t').collect();
        let [level, written, reaches, verdict] = fields[..] else { panic!("{line}") };
        if verdict != "same" {
            assert_eq!(verdict, "differs", "{line}");
            continue;
        }
        same += 1;
        for accent in [US, GB, AU] {
            assert_eq!(said(reaches, accent), said(written, accent), "{accent:?}, level {level}: {written}");
        }
    }
    assert!(same >= 25, "{same}");
}
