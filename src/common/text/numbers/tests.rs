//! Direct number-normalization regressions.

use super::{DOT_LEADER, NumberReader};
use crate::language::Language::{self, *};
use crate::text::marks::{ITEM_BREAK_MARK, LETTER_CODE_MARK, MINOR_BREAK_MARK};

/// The converter's marks: the short pause as a word of its own ...
fn brk() -> String {
    format!(" {MINOR_BREAK_MARK} ")
}
/// ... the longer pause between two items, a cell's contents and its address ...
fn item() -> String {
    format!(" {ITEM_BREAK_MARK} ")
}
/// ... and the mark after the letters of a designation.
const CODE: char = LETTER_CODE_MARK;

/// The languages that share the telephone numbers of `phone.rs` (groups as
/// cardinals, the pause after the subscriber's third digit). Spanish reads its
/// own (`languages/es/reading.rs`).
const GROUPED_TELEPHONES: [Language; 4] = [Croatian, Serbian, Bosnian, Slovenian];

fn numbers(language: Language, text: &str) -> String {
    NumberReader::new(language).convert_numbers(text)
}

fn digits(language: Language, text: &str) -> String {
    NumberReader::new(language).convert_digits(text)
}

/// The parts of a time or date with the short pause between them.
fn parts(parts: &[&str]) -> String {
    parts.join(&brk())
}

/// Expected group boundaries are independent of the parser; spell their
/// digits through the public digit-name API so the same matrix covers all
/// four languages.
fn phone_words(n: &NumberReader, groups: &str, by_digit: bool) -> String {
    let (sign, groups) = groups.strip_prefix("+ ").map_or(("", groups), |groups| ("+ ", groups));
    let groups: Vec<String> = groups
        .split('|')
        .map(|group| {
            if by_digit {
                group.bytes().map(|digit| n.digit_name(digit)).collect::<Vec<_>>().join(" ")
            } else {
                let zeros = group.bytes().take_while(|&b| b == b'0').count().min(group.len() - 1);
                let rest = &group[zeros..];
                let last =
                    if rest.len() == 1 { n.digit_name(rest.as_bytes()[0]).to_owned() } else { n.number_to_words(rest) };
                format!("{} ", n.digit_name(b'0')).repeat(zeros) + &last
            }
        })
        .collect();
    format!("{sign}{}", groups.join(", "))
}

#[test]
fn telephone_groups_honor_the_number_mode_in_every_language() {
    let cases = [
        ("+38641453375", "+ 386|41|453|375"),
        ("0038641453375", "00386|41|453|375"),
        ("00 386 41 453 375", "00386|41|453|375"),
        ("+386 41/453-375", "+ 386|41|453|375"),
        ("+\u{a0}386 41 453375", "+ 386|41|453|375"),
        ("+ 386 / 41 - 453375", "+ 386|41|453|375"),
        ("+385911234567", "+ 385|91|123|4567"),
        ("00385911234567", "00385|91|123|4567"),
        ("+385 91 123 4567", "+ 385|91|123|4567"),
        ("+385/91/1234/567", "+ 385|91|123|4567"),
        ("+385-91-1234567", "+ 385|91|123|4567"),
        ("+385\u{a0}91\u{202f}123\u{2009}4567", "+ 385|91|123|4567"),
        ("+385 91 0000001", "+ 385|91|000|0001"),
        ("+385 1 2345672", "+ 385|1|234|5672"),
        ("+38512345672", "+ 385|1|234|5672"),
        ("+38612345678", "+ 386|1|234|5678"),
        ("+38733123456", "+ 387|33|123|456"),
        ("+381111234567", "+ 381|11|123|4567"),
        ("+381230123456", "+ 381|230|123|456"),
        ("+381 230 1234567", "+ 381|230|123|4567"),
        ("+49123123456", "+ 49|12|312|3456"),   // ambiguous compact 9 digits: 2+7
        ("+49 123 123456", "+ 49|123|123|456"), // written code takes precedence
        ("+49 123 1234567", "+ 49|123|123|4567"),
        ("+49 12345 123456", "+ 49|12345|123|456"),
        ("+12025550123", "+ 1|202|555|0123"),
        ("0012025550123", "001|202|555|0123"),
        ("+74951234567", "+ 7|495|123|4567"),
        ("+442079460018", "+ 44|20|7946|0018"),
        ("+393331234567", "+ 39|333|123|4567"),
        ("+390212345678", "+ 39|02|1234|5678"),
        ("+385 (0)91 1234567", "+ 385|091|123|4567"),
        ("+385 (91) 123-4567", "+ 385|91|123|4567"),
        ("+3858001234", "+ 385|800|1234"),
        ("+80012345678", "+ 800|1234|5678"),
    ];
    for language in GROUPED_TELEPHONES {
        let n = NumberReader::new(language);
        for by_digit in [false, true] {
            let convert = |text: &str| if by_digit { n.convert_digits(text) } else { n.convert_numbers(text) };
            for (text, groups) in cases {
                let expected = phone_words(&n, groups, by_digit);
                assert_eq!(convert(text), expected, "{text} mode={by_digit} {language:?}");
                assert_eq!(convert(&format!("Telefon: {text}!")), format!("Telefon: {expected}!"));
                // Neither a preceding preposition nor a following noun may
                // decline the final digit or change it to a feminine form.
                assert_eq!(convert(&format!("do {text} ure")), format!("do {expected} ure"));
            }
            for phone in ["031123456", "031/123-456", "031 123 456", "(031) 123456"] {
                // Written domestic area codes are independent of the language.
                assert_eq!(convert(phone), phone_words(&n, "031|123|456", by_digit));
            }
        }
    }
    assert_eq!(digits(Slovenian, "+386 1 2222222"), "+ tri osem šest, ena, dve dve dve, dve dve dve dve");
    assert_eq!(digits(Slovenian, "031123456"), "nič tri ena, ena dve tri, štiri pet šest");
    assert_eq!(
        numbers(Croatian, "+385 91 1234567"),
        "+ tristo osamdeset pet, devedeset jedan, sto dvadeset tri, četiri tisuće petsto šezdeset sedam"
    );
}

/// A listener's report of November 2026: NVDA at the punctuation level "none"
/// takes the plus sign away before the synthesizer sees the text (and says
/// "plus" for it at the higher levels), so "+385 91 123 4567" had no pauses
/// and "+385911234567" was one long number.
#[test]
fn telephone_numbers_whose_plus_sign_a_screen_reader_took() {
    let cases = [
        ("385 91 123 4567", "385|91|123|4567"),
        ("385911234567", "385|91|123|4567"),
        ("385 91 1234567", "385|91|123|4567"),
        ("385/91/123-4567", "385|91|123|4567"),
        ("385 98 123 456", "385|98|123|456"),
        ("385 1 2345 672", "385|1|234|5672"),
        ("38512345672", "385|1|234|5672"),
        ("385 21 123 456", "385|21|123|456"),
        ("385 (0)91 1234567", "385|091|123|4567"),
        ("38641453375", "386|41|453|375"),
        ("386 41 453 375", "386|41|453|375"),
        ("386 1 234 5678", "386|1|234|5678"),
        ("387 33 123 456", "387|33|123|456"),
        ("387 61 123 456", "387|61|123|456"),
        ("381 11 123 4567", "381|11|123|4567"),
        ("381 64 123 4567", "381|64|123|4567"),
    ];
    for language in GROUPED_TELEPHONES {
        let n = NumberReader::new(language);
        for by_digit in [false, true] {
            let convert = |text: &str| if by_digit { n.convert_digits(text) } else { n.convert_numbers(text) };
            for (text, groups) in cases {
                let expected = phone_words(&n, groups, by_digit);
                assert_eq!(convert(text), expected, "{text} mode={by_digit} {language:?}");
                // What NVDA sends: a space where the sign was, two after the item
                assert_eq!(convert(&format!(" {text}  ")), format!(" {expected}  "));
                assert_eq!(convert(&format!("Telefon: {text}!")), format!("Telefon: {expected}!"));
                assert_eq!(convert(&format!("Nazovi {text} sutra")), format!("Nazovi {expected} sutra"));
                // The sign read out as a word, in either script
                assert_eq!(convert(&format!("plus {text}")), format!("plus {expected}"));
                assert_eq!(convert(&format!("Plus  {text}")), format!("Plus  {expected}"));
                assert_eq!(convert(&format!("плус {text}")), format!("плус {expected}"));
            }
            // After the word any country's number is one, as after the sign
            assert_eq!(
                convert("plus 44 20 7946 0018"),
                format!("plus {}", phone_words(&n, "44|20|7946|0018", by_digit))
            );
            assert_eq!(convert("plus 12025550123"), format!("plus {}", phone_words(&n, "1|202|555|0123", by_digit)));
        }
    }
}

#[test]
fn telephone_recognition_leaves_other_numeric_formats_alone() {
    let n = NumberReader::new(Croatian);
    assert_eq!(n.convert_numbers("+12"), "+dvanaest");
    assert_eq!(n.convert_numbers("+123456"), format!("+{}", n.number_to_words("123456")));
    assert_eq!(n.convert_numbers("+1234567890123456"), format!("+{}", n.number_to_words("1234567890123456")));
    // A long number that is no national number of the four countries stays a number
    assert_eq!(n.convert_numbers("38561453375"), n.number_to_words("38561453375"));
    assert_eq!(n.convert_numbers("49123123456"), n.number_to_words("49123123456"));
    for text in ["+1234567,5", "+385911234567.5", "ID+385911234567", "+385911234567kg", "+99912345678"] {
        assert!(!n.convert_numbers(text).contains(", "), "{text}");
    }
    assert_eq!(n.convert_numbers("1 000 000"), "milijun");
    assert_eq!(n.convert_numbers("12:30"), parts(&["dvanaest", "trideset"]));
    assert_eq!(n.convert_numbers("7.10.2026"), parts(&["sedmog", "desetog", "dvije tisuće dvadeset šeste"]));
    assert_eq!(n.convert_numbers("112"), "sto dvanaest");
    assert_eq!(n.convert_digits("112"), "jedan jedan dva");
    assert_eq!(
        n.convert_digits("+ 1 2 3,5 6,7 8 9,8 7 6"),
        "+ jedan dva tri, pet šest, sedam osam devet, osam sedam šest"
    );
    // Without the plus sign (see the test above) nothing else becomes a phone number
    for text in [
        "385",
        "385 kuna",
        "Imam 385 911 kuna",
        "385 911 234",
        "385 912 345 678",
        "3859112345",
        "38591123456789",
        "12 385 91 123 4567",
        "2 plus 385 91 1234567",
        "3,385 91 123 4567",
        "44 20 7946 0018",
        "1 202 555 0123",
        "38 591 123 4567",
        "385 61 234 567",
        "386 81 234 567",
        "387 21 234 567",
        "381 41 234 567",
    ] {
        assert!(!n.convert_numbers(text).contains(", "), "{text}");
        assert!(!n.convert_digits(text).contains(", "), "{text}");
    }
    // Newlines terminate phone candidates; multiple numbers remain separate.
    assert_eq!(
        n.convert_digits("+385911234567\n+38641453375"),
        format!("{}\n{}", phone_words(&n, "+ 385|91|123|4567", true), phone_words(&n, "+ 386|41|453|375", true))
    );
}

#[test]
fn slovenian_ordinal_noun_agreement() {
    for noun in ["dete", "letališče", "ognjišče", "igrišče", "središče", "nadstropje", "ime", "dekle"] {
        assert_eq!(numbers(Slovenian, &format!("1 {noun} ni 1. {noun}")), format!("eno {noun} ni prvo {noun}"));
        assert_eq!(numbers(Slovenian, &format!("3. {noun}")), format!("tretje {noun}"));
    }
    for (text, expected) in [
        ("1. ura", "prva ura"),
        ("do 1. ure", "do prve ure"),
        ("k 1. uri", "k prvi uri"),
        ("za 1. uro", "za prvo uro"),
        ("ob 1. uri", "ob prvi uri"),
        ("s 1. uro", "s prvo uro"),
        ("do 1. hiše", "do prve hiše"),
        ("s 3. hišo", "s tretjo hišo"),
        ("k 1. hišam", "k prvim hišam"),
        ("s 1. hišami", "s prvimi hišami"),
        ("v 1. hišah", "v prvih hišah"),
        ("s 1. hišama", "s prvima hišama"),
        ("do 1. letališča", "do prvega letališča"),
        ("k 1. letališču", "k prvemu letališču"),
        ("na 1. letališču", "na prvem letališču"),
        ("pred 1. letališčem", "pred prvim letališčem"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

#[test]
fn croatian_serbian_bosnian_ordinal_cases() {
    for language in [Croatian, Serbian, Bosnian] {
        let year = match language {
            Croatian => "dvije tisuće dvadeset",
            Serbian => "dve hiljade dvadeset",
            _ => "dvije hiljade dvadeset",
        };
        for (text, expected) in [
            ("1. godina", "prva godina"),
            ("do 1. godine", "do prve godine"),
            ("prema 1. godini", "prema prvoj godini"),
            ("u 1. godinu", "u prvu godinu"),
            ("u 1. godini", "u prvoj godini"),
            ("s 1. godinom", "s prvom godinom"),
            ("1. ženo", "prva ženo"),
            ("1. škole", "prve škole"),
            ("s 3. školom", "s trećom školom"),
            ("u 1. sobu", "u prvu sobu"),
            ("na 1. nagradu", "na prvu nagradu"),
            ("s 1. prijateljem", "s prvim prijateljem"),
            ("do 1. razreda", "do prvog razreda"),
            ("u 1. razredu", "u prvom razredu"),
            ("1. godine", "prve godine"),
            ("u 1. godinama", "u prvim godinama"),
            ("2026. godine", "YEAR šeste godine"),
            ("2026. godina", "YEAR šesta godina"),
            ("u 2026. godini", "u YEAR šestoj godini"),
        ] {
            assert_eq!(numbers(language, text), expected.replace("YEAR", year), "{text} {language:?}");
        }
        let minute = if language == Serbian { "s prvim minutom" } else { "s prvom minutom" };
        assert_eq!(numbers(language, "s 1. minutom"), minute);
        assert_eq!(numbers(language, "у 1. години"), "у prvoj години");
    }
}

/// One agrees with a feminine noun in -e and its other cases (the
/// maintainer's report of 2026-12-11, ISSUES.md I-50: "1 minute" was *jedno
/// minute*), with or without a preposition, also past a word of degree; the
/// neuters in -e stay neuter.
#[test]
fn one_agrees_with_a_feminine_noun_in_e() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("1 minute", "jedne minute"),
            ("prije 1 minute", "prije jedne minute"),
            ("prije otprilike 1 minute", "prije otprilike jedne minute"),
            ("1 ure", "jedne ure"),
            ("1 sekunde", "jedne sekunde"),
            ("1 godine", "jedne godine"),
            ("1 škole", "jedne škole"),
            ("1 litre", "jedne litre"),
            ("1 karte", "jedne karte"),
            ("1 teme", "jedne teme"),
            ("1 zemlje", "jedne zemlje"),
            ("za 1 minutu", "za jednu minutu"),
            ("u 1 minuti", "u jednoj minuti"),
            ("1 minuta", "jedna minuta"),
            ("2 minute", "TWO minute"),
            ("1 dijete", "jedno dijete"),
            ("1 ime", "jedno ime"),
            ("1 vrijeme", "jedno vrijeme"),
            ("1 srce", "jedno srce"),
            ("1 more", "jedno more"),
            ("1 polje", "jedno polje"),
            ("1 pitanje", "jedno pitanje"),
            ("1 igralište", "jedno igralište"),
            ("1 finale", "jedno finale"),
            ("1 rezime", "jedan rezime"),
            ("1 selo", "jedno selo"),
            ("1 stol", "jedan stol"),
        ] {
            let two = if language == Serbian { "dve" } else { "dvije" };
            assert_eq!(numbers(language, text), expected.replace("TWO", two), "{text} {language:?}");
        }
        // Serbian minut is masculine: s jednim minutom; minuti is minuta's
        // dative and locative in every language (minut has minutu)
        let with = if language == Serbian { "s jednim minutom" } else { "s jednom minutom" };
        assert_eq!(numbers(language, "s 1 minutom"), with, "{language:?}");
        assert_eq!(numbers(language, "1 minuti"), "jednoj minuti", "{language:?}");
        // the neuters in -đe, -će, -ce among the feminine genitives
        for (text, expected) in [
            ("1 oruđe", "jedno oruđe"),
            ("1 posuđe", "jedno posuđe"),
            ("1 drvce", "jedno drvce"),
            ("1 smeće", "jedno smeće"),
            ("1 svađe", "jedne svađe"),
            ("1 ulice", "jedne ulice"),
        ] {
            assert_eq!(numbers(language, text), expected, "{text} {language:?}");
        }
        assert_eq!(numbers(language, "1 urom"), "jednom urom", "{language:?}");
    }
}

#[test]
fn currency_formats_normalize_grouping_signs_and_affixes() {
    let amount = "dvije tisuće sto pedeset zarez nula nula";
    let million = "milijun dvjesto trideset četiri tisuće petsto šezdeset sedam zarez osamdeset devet";
    for (text, expected) in [
        ("2.150,00", "AMOUNT"),
        ("Stanje 2.150,00", "Stanje AMOUNT"),
        ("Račun 2.150,00", "Račun AMOUNT"),
        ("Saldo:2.150,00", "Saldo:AMOUNT"),
        ("-2.150,00", "minus AMOUNT"),
        ("−2.150,00", "minus AMOUNT"),
        ("- 2.150,00", "minus AMOUNT"),
        ("Stanje:-2.150,00", "Stanje:minus AMOUNT"),
        ("2 150,00", "AMOUNT"),
        ("2\u{a0}150,00", "AMOUNT"),
        ("2\u{202f}150,00", "AMOUNT"),
        ("2\u{2009}150,00", "AMOUNT"),
        ("2.150,00 €", "AMOUNT eura"),
        ("2.150,00€", "AMOUNT eura"),
        ("€2.150,00", "AMOUNT eura"),
        ("EUR 2.150,00", "AMOUNT eura"),
        ("2.150,00 EUR", "AMOUNT eura"),
        ("€ 2150.00", "AMOUNT eura"),
        ("2,150.00 €", "AMOUNT eura"),
        ("2'150.00 EUR", "AMOUNT eura"),
        ("2’150.00 EUR", "AMOUNT eura"),
        ("$2,150.00", "AMOUNT dolara"),
        ("$2.150,00", "AMOUNT dolara"),
        ("USD2,150.00", "AMOUNT dolara"),
        ("2,150.00USD", "AMOUNT dolara"),
        ("-$2,150.00", "minus AMOUNT dolara"),
        ("$-2,150.00", "minus AMOUNT dolara"),
        ("$ − 2,150.00", "minus AMOUNT dolara"),
        ("−2.150,00 €", "minus AMOUNT eura"),
        ("2.150,00€-", "minus AMOUNT eura"),
        ("$2,150.00-", "minus AMOUNT dolara"),
        ("($2,150.00)", "minus AMOUNT dolara"),
        ("$(2,150.00)", "minus AMOUNT dolara"),
        ("(2.150,00 €)", "minus AMOUNT eura"),
        ("+2.150,00 €", "plus AMOUNT eura"),
        ("2.150,00 €!", "AMOUNT eura!"),
        ("2.150,00- €", "minus AMOUNT eura"),
        ("2.150,00 € −", "minus AMOUNT eura"),
        ("$2,150", "dvije tisuće sto pedeset dolara"),
        ("€2.150", "dvije tisuće sto pedeset eura"),
        ("€2,150", "dva zarez jedan pet nula eura"),
        ("$1", "jedan dolar"),
        ("1€", "jedan euro"),
        ("21 €", "dvadeset jedan euro"),
        ("$0.00", "nula zarez nula nula dolara"),
        ("-€0,01", "minus nula zarez nula jedan eura"),
        ("$12.05", "dvanaest zarez nula pet dolara"),
        ("€1.234.567,89", "MILLION eura"),
        ("$1,234,567.89", "MILLION dolara"),
    ] {
        let expected = expected.replace("AMOUNT", amount).replace("MILLION", million);
        assert_eq!(numbers(Croatian, text), expected, "{text}");
    }
    assert_eq!(numbers(Croatian, "-2.500,00"), "minus dvije tisuće petsto zarez nula nula");
    assert_eq!(numbers(Croatian, "Stanje 2.150"), "Stanje dvije tisuće sto pedeset");
    assert_eq!(digits(Croatian, "-2.500,00 €"), "minus dva pet nula nula zarez nula nula eura");
    assert_eq!(digits(Croatian, "$2,150.00"), "dva jedan pet nula zarez nula nula dolara");
    assert_eq!(digits(Croatian, "− 2500"), "minus dva pet nula nula");
}

/// A code review's finding: a price with a dash after it was read as negative
/// where the dash was followed by anything but a word or a number.
#[test]
fn a_dash_after_a_price_is_not_a_minus() {
    for text in [
        "Karta 20 € - Novo",
        "Karta 20 € - (novo)",
        "Karta 20 € - [novo]",
        "Cijena je 20 EUR - \"akcija\"",
        "Cijena je 20 EUR - 'akcija'",
        "Cijena je 20 EUR - *akcija*",
        "Karta $20 - (new)",
        "Karta 20 € − (novo)",
        "Karta 20 € -- novo",
        "Karta 20 €-(novo)",
        "Karta 20 €-\"akcija\"",
        "Karta 20 €--",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            assert!(!numbers(language, text).contains("minus"), "{text}: {}", numbers(language, text));
            assert!(!digits(language, text).contains("minus"), "{text}: {}", digits(language, text));
        }
    }
    assert_eq!(numbers(Croatian, "Karta 20 € - 30 €"), "Karta dvadeset eura - trideset eura");
    // The minus of a balance, wherever nothing goes on behind it: at the end
    // of the text, the sentence or the line, whatever the next line begins
    // with, before what closes, and in the cell of a table
    let twenty = "minus dvadeset eura";
    for (text, expected) in [
        ("Stanje 20 €-", "Stanje MINUS"),
        ("Stanje 20 €- (dug)", "Stanje MINUS (dug)"),
        ("Stanje 20 €-, dug", "Stanje MINUS, dug"),
        ("Stanje 20 €-\nDug", "Stanje MINUS\nDug"),
        ("Stanje 20 € -", "Stanje MINUS"),
        ("Stanje 20 € - ", "Stanje MINUS "),
        ("Stanje 20 € -.", "Stanje MINUS."),
        ("Stanje 20 € - .", "Stanje MINUS ."),
        ("Stanje 20 € - , dug", "Stanje MINUS , dug"),
        ("Stanje \"20 € -\"", "Stanje \"MINUS\""),
        ("Stanje \"20 € -\" je dug", "Stanje \"MINUS\" je dug"),
        ("**Stanje: 20 € -**", "**Stanje: MINUS**"),
        ("(stanje 20 € -)", "(stanje MINUS)"),
        ("(stanje 20 € - )", "(stanje MINUS )"),
        ("Stanje (20 € - )", "Stanje (MINUS )"),
        ("| Stanje | 20 € - | siječanj |", "| Stanje | MINUS | siječanj |"),
        ("Stanje: 20 € -\n\nLijep pozdrav", "Stanje: MINUS\n\nLijep pozdrav"),
        ("Kupnja 20 € -\r\nUplata 20 € -", "Kupnja MINUS\r\nUplata MINUS"),
        ("20 € -\n+20 €", "MINUS\nplus dvadeset eura"),
        ("20 EUR -\nEUR 20 -", "MINUS\nMINUS"),
        ("20- €", "MINUS"),
    ] {
        assert_eq!(numbers(Croatian, text), expected.replace("MINUS", twenty), "{text}");
    }
}

/// Prices with a dash or in brackets behind other text (the maintainer's
/// report of 2026-12-24: "Karta €20 - €30" was heard as a subtraction).
#[test]
fn a_price_behind_a_dash_or_in_brackets_is_not_negative() {
    for text in [
        "Karta €20 - €30",
        "€20 – €30",
        "20 € - €30",
        "20 € - 30 €",
        "EUR 20 - EUR 30",
        "20 EUR - 30 EUR",
        "20 EUR\u{A0}–\u{A0}30 EUR",
        "20 - 30 €",
        "20 – 30 €",
        "20 - EUR 30",
        "20 - € 30",
        "2.150,00 € - 3.150,00 €",
        "2.150,00 - 3.150,00",
        "10.11.2026 - 30,00 €",
        "€20 - 30",
        // Written together
        "€20-€30",
        "€20–€30",
        "$20-$30",
        "20$-30$",
        "20 $-30 $",
        "20€-30€",
        "20-€30",
        "EUR 20-EUR 30",
        "20 EUR-30 EUR",
        "20 EUR–30 EUR",
        // Behind a word, a quotation, a bracket, an emoji
        "Pizza - 8 €",
        "Pizza – 8 €",
        "Pizza - €8",
        "**Pizza** - 8 €",
        "\"Pizza\" - 8 €",
        "„Pizza“ - 8 €",
        "Pizza (velika) - 8 €",
        "Disney+ - 8,99 €",
        "Hladnjak A++ - 399 €",
        "TV 55″ - 499 €",
        "Pizza\u{200E} - 8 €",
        "Kava \u{2615} - 2 €",
        "Pizza \u{1F355} - 8 €",
        "Račun EUR - 20 €",
        "Karta - 20 € -",
        "Karta - 20 € - novo",
        // In brackets
        "Pizza (8 €)",
        "Pizza (€8)",
        "Pizza **(8 €)**",
        "Dostava (5 €), pizza (8 €)",
        "100 $ (92 €)",
        "100 USD (92 €)",
        "Karta - (20 €)",
        "20 € - (30 €)",
        "Karte (€20 - €30)",
        "Karte (€8 po komadu)",
        "Uplata (+20 €)",
        "(+20 €)",
        "€1 000 - 1 500",
        // The hyphen is a cell or an item of its own
        "Pizza\t-\t8 €",
        "Pizza\t-\t-\t8 €",
        "Naknada:\t-\t8 €",
        "20 €  -  30 €",
        "20 €  -  -  30 €",
        "Pizza\t8 €\t-",
        "Pizza  8 €  -  ",
        "Kruh  5  -  EUR  8,00  ",
        "Cijena 939 € -> 799 €",
        "Price $20->$15",
        "Cijena u USD ($20)",
        "1000 ¥ (6 €)",
        "500 ₺ - 12 €",
        "C# - 30 €",
        "Cafe\u{301} - 2 €",
        "Srce \u{2764}\u{FE0F} - 2 €",
        "20 €-EUR 30",
        "€1.000,50 - 30",
        "€1’000 - 30",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            for read in [numbers(language, text), digits(language, text)] {
                assert!(!read.contains("minus"), "{text}: {read}");
                // Every price got its currency's noun
                let unread = ["€", "$", "EUR", "USD"].iter().any(|currency| read.contains(currency));
                assert!(!unread || text.starts_with("Račun") || text.contains("u USD"), "{text}: {read}");
            }
        }
    }
    // Still negative: written on to the amount, at the beginning of a text, a
    // line, a screen reader's item or a cell, behind a colon or a bullet,
    // behind its own currency, and with the minus sign itself
    for text in [
        "Konzum -30,00 €",
        "€20 -€30",
        "20 € -30 €",
        "- 30 €",
        "(30 €)",
        "\"(30 €)\"",
        "**(30 €)**",
        "Stanje: - 30 €",
        "Stanje: (30 €)",
        "Stanje: **(30 €)**",
        "Dug\n- 30 €",
        "Dug\r - 30 €",
        "Dug\n(30 €)",
        "• - 30 €",
        "* - 30 €",
        "Konzum  - 30 €",
        "Konzum  (30 €)",
        "Konzum\t(30 €)",
        "| Dug | - 30 € |",
        "| Dug | (30 €) |",
        "$ - 2,150.00",
        "$(2,150.00)",
        "$ (2,150.00)",
        "€-30",
        "€20 − €30",
        "Konzum − 30 €",
        "2.150,00- €",
        // The sign and the currency behind the amount, and more on the line
        "Konzum 30,00- EUR 24.12.2026.",
        "Konzum 30,00 - EUR 24.12.2026.",
        "Konzum 30,00 - EUR 24.12.",
        "Konzum 30,00 - EUR 24. 12.",
        "Konzum 30,00 - EUR 24. prosinca",
        "Konzum 30,00 -EUR 10:35",
        "Konzum 30,00 - EUR 10 %",
        "Konzum 30,00 - EUR 091 234",
        "Konzum 30,00- EUR 5 kom",
        "Kupnja 50,00- EUR 1.250,00 EUR",
        "Kupnja\t50,00- €\t1.250,00 €",
        "Stanje 2.150,00- €  3.000,00 €",
        // The cell or the item before it has an amount of its own
        "Dobit\t1.000 €\t(500 €)",
        "Dobit\t1.000 €\t- 500 €",
        "Dobit  1.000 EUR  (500 EUR)  ",
        "20 €  - 30 €",
        "Konzum\t30,00 €-\t5 kom",
        "Konzum  30,00 €-  Zagreb",
        "Pizza -\t(8 €)",
        "Konzum\t-   30,00 €",
        "EUR (2,150.00)",
        "EUR - 30",
        "Stanje: -EUR 30,00",
        "20 -EUR 30",
        "-  30 €",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            for read in [numbers(language, text), digits(language, text)] {
                assert_eq!(read.matches("minus").count(), 1, "{text}: {read}");
                let unread = ["€", "$", "EUR", "USD"].iter().any(|currency| read.contains(currency));
                assert!(!unread, "{text}: {read}");
            }
        }
    }
    let range = |a: &str, b: &str| format!("{a} -{}{b}", brk());
    for (text, words, by_digit) in [
        ("Karta €20 - €30", "Karta dvadeset eura - trideset eura", "Karta dva nula eura - tri nula eura"),
        ("€20-€30", "dvadeset eura-trideset eura", "dva nula eura-tri nula eura"),
        ("20 EUR - 30 EUR", "dvadeset eura - trideset eura", "dva nula eura - tri nula eura"),
        ("Pizza (8 €)", "Pizza (osam eura)", "Pizza (osam eura)"),
        ("100 $ (92 €)", "sto dolara (devedeset dva eura)", "jedan nula nula dolara (devet dva eura)"),
        // The short pause keeps a number without a currency apart from the
        // amount: 300 - 50 is not 350
        ("Soba 300 - 50 €", &range("Soba tristo", "pedeset eura"), &range("Soba tri nula nula", "pet nula eura")),
        ("20 - EUR 30", &range("dvadeset", "trideset eura"), &range("dva nula", "tri nula eura")),
        ("€1 000 - €2 000", "tisuću eura - dvije tisuće eura", "jedan nula nula nula eura - dva nula nula nula eura"),
        // (a range in whole numbers since 2026-12-25, I-153)
        ("€20–30", "dvadeset do trideset eura", "dva nula eura– tri nula"),
        ("(+20 €)", "(plus dvadeset eura)", "(plus dva nula eura)"),
        // Without the pause it is 350 euros
        ("Soba 300 (50 €)", "Soba tristo ( \u{FDD0} pedeset eura)", "Soba tri nula nula ( \u{FDD0} pet nula eura)"),
        // Two amounts, two signs
        (
            "30,00 €-\t(500 €)",
            "minus trideset zarez nula nula eura\tminus petsto eura",
            "minus tri nula zarez nula nula eura\tminus pet nula nula eura",
        ),
        // Written together it is the range it was
        ("20-30 €", "dvadeset do trideset eura", "dva nula-tri nula €"),
        // A dash between numbers without a currency; digit by digit it was a
        // minus until later that day (I-111)
        ("20 - 30", "dvadeset - trideset", &range("dva nula", "tri nula")),
        // (a calculation since 2026-12-29, I-259)
        ("5 - 3 = 2", "pet minus tri = dva", "pet minus tri = dva"),
        ("Karta - 30", "Karta - trideset", "Karta - tri nula"),
    ] {
        assert_eq!(numbers(Croatian, text), words, "{text}");
        assert_eq!(digits(Croatian, text), by_digit, "{text}");
    }
    // The word before the dash or the bracket still decides the noun's case
    assert_eq!(numbers(Slovenian, "Stane 3 €"), "Stane tri evre");
    assert_eq!(numbers(Slovenian, "Stane - 3 €"), "Stane - tri evre");
    assert_eq!(numbers(Slovenian, "Stane (3 €)"), "Stane (tri evre)");
    assert_eq!(numbers(Slovenian, "Stane - (3 €)"), "Stane - (tri evre)");
    assert_eq!(numbers(Croatian, "Stanje $-30 USD"), "Stanje minus trideset dolara USD");
    assert_eq!(digits(Croatian, "$-20\u{1F355}"), "$minus dva nula\u{1F355}");
    assert_eq!(numbers(Croatian, "$(+20)"), "plus dvadeset dolara");
    // Two columns of an account with one blank between them
    for text in ["Gubitak: (1.204 €) (350 €)", "Loss: ($1,204) ($350)", "Loss: $(1,204) ($350)"] {
        assert_eq!(numbers(Croatian, text).matches("minus").count(), 2, "{text}");
        assert_eq!(digits(Croatian, text).matches("minus").count(), 2, "{text}");
    }
    // A number looks back along its line only from a sign
    let start = std::time::Instant::now();
    digits(Croatian, &"12,5\t".repeat(20_000));
    assert!(start.elapsed().as_secs() < 5);
    assert_eq!(numbers(Slovenian, "Karta - 3 €"), "Karta - trije evri");
}

/// A price without cents, with a dash in their place (I-108): the currency
/// was not the amount's, and in "8,- € - 10,- €" it was taken for the next
/// amount's, which became negative.
#[test]
fn a_dash_in_place_of_the_cents_is_not_spoken() {
    for text in [
        "8,- €",
        "8,-€",
        "8,-- €",
        "8,\u{2013} €",
        "8,\u{2014} €",
        "8.- €",
        "8,-\u{A0}€",
        "8,- EUR",
        "€ 8,-",
        "€8,-",
        "EUR 8,--",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            let plain = "Kava 8 € i kolač";
            let written = format!("Kava {text} i kolač");
            assert_eq!(numbers(language, &written), numbers(language, plain), "{written} {language:?}");
            assert_eq!(digits(language, &written), digits(language, plain), "{written} {language:?}");
        }
    }
    for (text, expected) in [
        ("1,- €", "jedan euro"),
        ("2,- €", "dva eura"),
        ("1.250,- €", "tisuću dvjesto pedeset eura"),
        ("1 250,- €", "tisuću dvjesto pedeset eura"),
        ("1.250.- €", "tisuću dvjesto pedeset eura"),
        ("1,250.- $", "tisuću dvjesto pedeset dolara"),
        ("Cijena: 8,- € - 10,- €", "Cijena: osam eura - deset eura"),
        ("€8,- - €10,-", "osam eura - deset eura"),
        ("8,- - 10,- €", "osam,- - deset eura"),
        ("20,-€-30,-€", "dvadeset eura-trideset eura"),
        ("€20,--€30,-", "dvadeset eura-trideset eura"),
        ("Pizza - 8,- €", "Pizza - osam eura"),
        ("Pizza (8,- €)", "Pizza (osam eura)"),
        ("Kava 8,- (10 €)", "Kava osam,- (deset eura)"),
        ("8,- €/kom", "osam eura/kom"),
        // The sign of the amount is still its sign
        ("Stanje: -8,- €", "Stanje: minus osam eura"),
        ("Stanje: (8,- €)", "Stanje: minus osam eura"),
        ("Stanje 8,- €-", "Stanje minus osam eura"),
        // Other dashes behind a comma
        ("Kava 8,-", "Kava osam,-"),
        ("Kava 8, - novo 10 €", "Kava osam, - novo deset eura"),
        ("€8,-5", "osam eura,-pet"),
        ("8,50- €", "minus osam zarez pedeset eura"),
    ] {
        assert_eq!(numbers(Croatian, text), expected, "{text}");
    }
    assert_eq!(numbers(Slovenian, "za 3,- €"), "za tri evre");
}

/// Behind a telephone number a price or another number became its last group
/// (I-109: "petsto šezdeset sedam, osamsto dvadeset"), or the number was read
/// without its groups.
#[test]
fn a_number_behind_a_telephone_number_is_not_its_last_group() {
    let phones = [
        ("+385 91 234 5678", "+ 385|91|234|5678"),
        ("+385912345678", "+ 385|91|234|5678"),
        ("+385/91/234-5678", "+ 385|91|234|5678"),
        ("+385 91 - 234 - 5678", "+ 385|91|234|5678"),
        ("+385 (0)91 234 5678", "+ 385|091|234|5678"),
        ("00385 91 234 5678", "00385|91|234|5678"),
        ("385 91 234 5678", "385|91|234|5678"), // the plus sign taken by a screen reader
        ("plus 385 91 234 5678", "plus 385|91|234|5678"),
        ("+385 21 123 456", "+ 385|21|123|456"),
        ("+386 41 453 375", "+ 386|41|453|375"),
        ("+49 30 123456", "+ 49|30|123|456"),
        ("+1 202 555 0123", "+ 1|202|555|0123"),
        ("091 234 5678", "091|234|5678"),
        ("031 123 456", "031|123|456"),
        ("0800 1234", "0800|1234"),
    ];
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        let n = NumberReader::new(language);
        for by_digit in [false, true] {
            let convert = |text: &str| if by_digit { n.convert_digits(text) } else { n.convert_numbers(text) };
            for (phone, groups) in phones {
                let (word, groups) = groups.strip_prefix("plus ").map_or(("", groups), |groups| ("plus ", groups));
                let phone_words = format!("{word}{}", phone_words(&n, groups, by_digit));
                // Read as on their own, with the pause of the groups before them
                for (between, behind) in [
                    (" - ", "20 €"),
                    (" \u{2013} ", "20 €"),
                    (" - ", "€20"),
                    (" - ", "1.250,- €"),
                    (" - ", "24 sata"),
                    (" - ", "9"),
                    (" - ", "8:30"),
                    (" - ", "091 234 5679"),
                    (" / ", "091 234 5679"),
                    (" (", "24 sata)"),
                    (" ", "20 €"),
                    (" ", "€20"),
                    ("  ", "20 €  "), // two items of a screen reader
                    ("\t", "20"),
                ] {
                    let text = format!("Taksi {phone}{between}{behind}");
                    let expected = format!("Taksi {phone_words},{between}{}", convert(behind));
                    assert_eq!(convert(&text), expected, "{text} mode={by_digit} {language:?}");
                }
                let text = format!("Taksi {phone} (20 €)");
                let price = convert("Pizza (20 €)").replace("Pizza", "");
                assert_eq!(
                    convert(&text),
                    format!("Taksi {phone_words},{price}"),
                    "{text} mode={by_digit} {language:?}"
                );
            }
        }
        // A dash, a slash or a blank inside a number, also with blanks around it
        for (text, groups) in [
            ("+385 91 - 234 - 5678", "+ 385|91|234|5678"),
            ("+385 1 - 2345 678", "+ 385|1|234|5678"),
            ("+385 91 / 123 / 45 - 67", "+ 385|91|123|4567"),
            ("+381 64 12 34 - 567", "+ 381|64|123|4567"),
            ("+7 495 123 - 45 - 67", "+ 7|495|123|4567"),
            ("+90 212 123 45 - 67", "+ 90|212|123|4567"),
            ("+55 11 91234 - 5678", "+ 55|11|912|345|678"),
            ("+49 151 1234 5678", "+ 49|151|1234|5678"),
            ("091 - 234 - 5678", "091|234|5678"),
            ("0800 123 - 456", "0800|123|456"),
            ("0800 / 12 / 34", "0800|1234"),
        ] {
            assert_eq!(n.convert_numbers(text), phone_words(&n, groups, false), "{text} {language:?}");
        }
    }
}

/// A telephone number wholly in brackets, as behind a name, lost the pauses
/// between its groups (I-119): the bracket was taken for that of an area code.
#[test]
fn a_telephone_number_in_brackets_keeps_its_groups() {
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        let n = NumberReader::new(language);
        for by_digit in [false, true] {
            let convert = |text: &str| if by_digit { n.convert_digits(text) } else { n.convert_numbers(text) };
            // As without the brackets; how a compact number divides is each
            // language's own (091 is a network code in Croatia, not in Serbia)
            #[rustfmt::skip]
            let texts = [
                "091 234 5678", "0912345678", "01/2345-678", "(091) 234 5678", "+385 91 234 5678", "385 91 234 5678",
                "+385912345678", "0800 1234",
            ];
            for text in texts {
                let words = convert(text);
                assert!(words.contains(", "), "{text} {language:?}: {words}");
                for (before, after) in [("Ivan (", ")"), ("Ivan (", "), Ana"), ("Ivan (tel: ", ")"), ("Ivan [", "]")] {
                    let text = format!("{before}{text}{after}");
                    assert_eq!(
                        convert(&text),
                        format!("{before}{words}{after}"),
                        "{text} mode={by_digit} {language:?}"
                    );
                }
            }
            assert_eq!(convert("Ivan (091 234 5678)"), format!("Ivan ({})", phone_words(&n, "091|234|5678", by_digit)));
            // The bracket of a code goes with the number
            for text in ["(+385) 91 234 5678", "(+385)91/234-5678", "+385 (91) 234 5678"] {
                assert_eq!(convert(text), phone_words(&n, "+ 385|91|234|5678", by_digit), "{text} {language:?}");
            }
        }
    }
    assert_eq!(numbers(Croatian, "Ivan (1985)"), "Ivan (tisuću devetsto osamdeset pet)");
    assert_eq!(numbers(Croatian, "Soba (12)"), "Soba (dvanaest)");
}

/// A period or a comma with a blank behind it is no decimal separator: the
/// number after "Tel." lost its groups where a screen reader had taken the
/// plus sign (I-120).
#[test]
fn a_telephone_number_without_its_plus_sign_follows_a_period_or_a_comma() {
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        let n = NumberReader::new(language);
        for by_digit in [false, true] {
            let convert = |text: &str| if by_digit { n.convert_digits(text) } else { n.convert_numbers(text) };
            for before in ["Tel. ", "Tel.  ", "Ivan (tel. ", "Nazovi, "] {
                for (text, groups) in [
                    ("385 91 234 5678", "385|91|234|5678"),
                    ("385912345678", "385|91|234|5678"),
                    ("386 41 453 375", "386|41|453|375"),
                ] {
                    let expected = format!("{before}{}", phone_words(&n, groups, by_digit));
                    assert_eq!(convert(&format!("{before}{text}")), expected, "{text} mode={by_digit} {language:?}");
                }
            }
            let (first, second) =
                (phone_words(&n, "385|91|234|5678", by_digit), phone_words(&n, "385|1|234|5678", by_digit));
            assert_eq!(convert("385 91 234 5678, 385 1 2345 678"), format!("{first}, {second}"), "{language:?}");
            // Glued to the number it still is one, and other numbers stay numbers
            for text in ["3,385 91 123 4567", "1.385 91 123 4567"] {
                assert!(!convert(text).contains(", "), "{text} {language:?}");
            }
        }
    }
    assert_eq!(numbers(Croatian, "Ukupno. 385 911 234"), numbers(Croatian, "Ukupno. 385911234"));
    assert_eq!(numbers(Croatian, "Imam 2, 385 kuna"), "Imam dva, tristo osamdeset pet kuna");
}

/// Behind a typographic quotation mark a number was the rest of a word, and
/// before one its sign was glued to a letter (I-118): „Kava 8 €“ had no
/// *eura*, „7. listopada“ was *sedam. listopada*.
#[test]
fn typographic_quotation_marks_are_what_the_straight_ones_are() {
    #[rustfmt::skip]
    let forms = [
        "8 €", "€8", "8 EUR", "EUR 8", "$8", "1.250,50 €", "2.150,00", "-8 €", "- 8 €", "8 €-", "8 € -", "(8 €)", "8,- €",
        "€ 8,-", "Kava 8 €", "Stanje -8 €", "Stanje: 20 €-", "20-30 €", "€20-€30", "20 € - 30 €", "1 €", "2 €", "5 %",
        "20 °C", "-5 °C", "-5", "T-2", "1250", "1.250", "3,14", "3.14", "7. listopada", "7. listopada 2026.", "1990. godine",
        "1. mjesto", "u 1. razredu", "v 1. razredu", "18.11.2026.", "12:30", "u 8.30", "ob 8.30", "1991.-2000.", "2-3 dana",
        "2x", "2-godišnji", "2-krat", "1 kuća", "2 kuće", "1 000 000", "A17", "MP3", "007", "192.168.1.1", "091 234 5678",
        "+385912345678", "385 91 234 5678", "(091) 234 5678", "Nazovi 091 234 5678", "10-15 %", "5kg",
    ];
    for language in Language::ALL {
        for form in forms {
            for (open, close) in
                [("„", "“"), ("„", "”"), ("“", "”"), ("»", "«"), ("«", "»"), ("‚", "‘"), ("‘", "’"), ("‹", "›")]
            {
                let straight = format!("Naziv \"{form}\" je");
                let written = format!("Naziv {open}{form}{close} je");
                for read in [numbers, digits] {
                    let expected = read(language, &straight).replacen('"', open, 1).replacen('"', close, 1);
                    assert_eq!(read(language, &written), expected, "{written} {language:?}");
                }
            }
        }
    }
    assert_eq!(numbers(Croatian, "„Kava 8 €“"), "„Kava osam eura“");
    assert_eq!(numbers(Croatian, "„7. listopada“"), "„sedmog listopada“");
    assert_eq!(numbers(Croatian, "„1. mjesto“"), "„prvo mjesto“");
    assert_eq!(numbers(Croatian, "»2 kuće«"), "»dvije kuće«");
    assert_eq!(numbers(Slovenian, "»v 1. razredu«"), "»v prvem razredu«");
    assert_eq!(numbers(Serbian, "„у 1. години“"), "„у prvoj години“");
    // An ellipsis is no letter either; a dash before a quotation is no minus
    assert_eq!(numbers(Croatian, "Samo 8 €…"), "Samo osam eura…");
    assert_eq!(numbers(Croatian, "Karta 20 € - „akcija“"), "Karta dvadeset eura - „akcija“");
    assert_eq!(numbers(Croatian, "Karta 20 € - “akcija”"), "Karta dvadeset eura - “akcija”");
    // A Cyrillic letter that ends in the byte of a quotation mark is a letter
    assert_eq!(numbers(Serbian, "М-5"), "М-pet");
}

/// Web pages and typesetters write a no-break space where a number belongs to
/// its word. To the number reader it was a letter, or no blank (I-121): *do 7.
/// listopada* was *do sedam. listopada*, *1 000 000* was read digit by digit.
#[test]
fn a_no_break_space_is_an_ordinary_blank() {
    // No-break, narrow no-break, thin, figure and hair space, em space, ideographic space
    const SPACES: [char; 7] = ['\u{A0}', '\u{202F}', '\u{2009}', '\u{2007}', '\u{200A}', '\u{2003}', '\u{3000}'];
    // The underscore stands for the space
    #[rustfmt::skip]
    let forms = [
        "do_7. listopada", "7._listopada", "7._listopada_2026.", "u_1. razredu", "na_1._mjestu", "1._mjesto", "v_1._razredu",
        "od_1990._godine", "u_21._stoljeću", "za_2 kuće", "2_kuće", "1_kuća", "21_godina", "u_5_sati", "s_1_prijateljem",
        "u_1._години", "ima_1_000_000_ljudi", "ima_1.250_ljudi", "1_000,50_€", "od_10-15_dana", "od_5_do_10_%", "traje_2x",
        "Kava_8_€", "Kava_8_EUR", "Kava_8,-_€", "€_8", "Pizza_-_8 €", "Stanje_-8 €", "bilo je_-5_°C", "od_5_%", "20_°C",
        "5_kg", "oko_3,14", "3.14", "u_12:30", "u_8.30", "od_8.30_do_16.00", "ob_10:00_uri", "rok_18._11._2026.", "Danas_je_16.4.2026.",
        "18._XI._2026.", "5._3.", "Danas_je_16._4.", "od_1._12._do_5._12.", "Nazovi_091_234_5678", "Tel._385_91_234_5678",
        "Tel._+385_91_234_5678", "+_385_91_234_5678", "plus_385_91_234_5678", "Taksi_+385_91_234_5678_-_20_€",
        "soba_A17", "MP_3._datoteka", "MP3_128 kbps", "Marijan__A_3__", "1_2_3", "+_1_2_3,5_6,7_8_9,8_7_6", "Kava_je_topla.",
    ];
    for language in Language::ALL {
        for form in forms {
            let blank = form.replace('_', " ");
            for space in SPACES {
                let written = form.replace('_', &space.to_string());
                assert_eq!(numbers(language, &written), numbers(language, &blank), "{written:?} {language:?}");
                assert_eq!(digits(language, &written), digits(language, &blank), "{written:?} {language:?}");
            }
        }
    }
    assert_eq!(numbers(Croatian, "do\u{A0}7.\u{A0}listopada"), "do sedmog listopada");
    assert_eq!(numbers(Croatian, "u\u{A0}1.\u{A0}razredu"), "u prvom razredu");
    assert_eq!(numbers(Croatian, "za\u{A0}2\u{A0}kuće"), "za dvije kuće");
    assert_eq!(numbers(Croatian, "ima 1\u{202F}000\u{202F}000 ljudi"), "ima milijun ljudi");
    assert_eq!(numbers(Serbian, "у\u{A0}1.\u{A0}години"), "у prvoj години");
    assert_eq!(numbers(Slovenian, "v\u{A0}1.\u{A0}razredu"), "v prvem razredu");
    // A line's end is none: the lines do not join
    for line_end in ["\u{2028}", "\u{2029}", "\u{85}", "\n"] {
        assert!(numbers(Croatian, &format!("Kuća 1{line_end}000")).contains(line_end), "{line_end:?}");
    }
}

/// A code review's finding of 2026-12-24 (I-111): digit by digit every dash
/// with a blank before it was the minus of the number behind it, so opening
/// hours were read as a subtraction. The whole-number mode never did that.
#[test]
fn digit_by_digit_a_dash_before_a_number_is_not_a_minus() {
    for text in [
        "Radno vrijeme 8:00 - 16:00",
        "Radno vrijeme 8:00 \u{2013} 16:00",
        "Radno vrijeme 8 - 16",
        "Poglavlje - 5",
        "Poglavlje \u{2013} 5",
        "Utorak - 24.12.2026.",
        "24.12.2026. - 31.12.2026.",
        "Zagreb - 10000",
        "(novo) - 5",
        "Disney+ - 8",
        "Autobus  -  5  ",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            for read in [numbers(language, text), digits(language, text)] {
                assert!(!read.contains("minus"), "{text}: {read}");
            }
        }
    }
    // Still the sign of the number: written on to it, at a beginning, and the
    // minus sign itself
    for text in [
        "Temperatura -5",
        "20 -30",
        "- 5",
        "-5",
        "Temperatura: - 5",
        "Jutro\n- 5",
        "\u{2022} - 5",
        "Jutro  - 5",
        "x = - 5",
        "Temperatura \u{2212} 5",
        "20 \u{2212} 5",
    ] {
        for language in [Croatian, Serbian, Bosnian, Slovenian] {
            let read = digits(language, text);
            assert_eq!(read.matches("minus").count(), 1, "{text}: {read}");
        }
    }
    // Two numbers are kept apart: 20 - 30 is not 2030
    let hours = |hour: &str| parts(&[hour, "nula nula"]);
    assert_eq!(digits(Croatian, "8:00 - 16:00"), format!("{} -{}{}", hours("osam"), brk(), hours("šesnaest")));
    assert_eq!(digits(Croatian, "Poglavlje - 5"), "Poglavlje - pet");
    assert_eq!(digits(Croatian, "Vrata 3 - 5"), format!("Vrata tri -{}pet", brk()));
    // Written together it is what it was
    assert_eq!(digits(Croatian, "T-2, 716-844"), "T-dva, sedam jedan šest-osam četiri četiri");
}

#[test]
fn currency_reading_keeps_the_language_and_ordinary_numeric_meanings() {
    assert_eq!(numbers(Serbian, "-2.150,00 €"), "minus dve hiljade sto pedeset zarez nula nula evra");
    assert_eq!(numbers(Bosnian, "$2,150.00"), "dvije hiljade sto pedeset zarez nula nula dolara");
    assert_eq!(numbers(Slovenian, "2.150,00 €"), "dva tisoč sto petdeset celih nič nič evra");
    assert_eq!(numbers(Slovenian, "do €1"), "do enega evra");
    assert_eq!(numbers(Slovenian, "s 3 €"), "s tremi evri");
    assert_eq!(digits(Slovenian, "€2,00"), "dve vejica nič nič evra");
    let n = NumberReader::new(Croatian);
    assert_eq!(n.convert_numbers("3.14"), "tri\u{2024}četrnaest");
    assert_eq!(n.convert_numbers("7.10.2026"), parts(&["sedmog", "desetog", "dvije tisuće dvadeset šeste"]));
    assert_eq!(n.convert_numbers("12:30"), parts(&["dvanaest", "trideset"]));
    assert_eq!(
        n.convert_numbers("192.168.1.1"),
        "sto devedeset dva\u{2024}sto šezdeset osam\u{2024}jedan\u{2024}jedan"
    );
    assert_eq!(n.convert_numbers("T-2"), "T-dva");
    assert_eq!(n.convert_numbers("1€2€"), "jedan euro dva eura");
    assert!(!n.convert_numbers("1991-2000").contains("minus"));
    assert_eq!(n.convert_digits("091/123-4567"), phone_words(&n, "091|123|4567", true));
    assert!(!n.convert_numbers("(2.150,00)").contains("minus"));
    assert!(!n.convert_numbers("$2.00-3.00").contains("minus"));
    assert_eq!(
        n.convert_numbers("2.150,00\n3.150,00"),
        "dvije tisuće sto pedeset zarez nula nula\ntri tisuće sto pedeset zarez nula nula"
    );
}

/// A listener's report of November 2026: a screen reader says a cell's contents
/// and then its address, and "Marjan A17" was heard as "Marijana 17"; the hours
/// ran into the minutes and the day into the month. The converter leaves a
/// short pause (`MINOR_BREAK_MARK`) between them and marks the letters of the
/// address as letters (`LETTER_CODE_MARK`).
#[test]
fn clock_times_and_numeric_dates_have_a_short_pause_between_their_parts() {
    let n = NumberReader::new(Croatian);
    assert_eq!(n.convert_numbers("12:30:45"), parts(&["dvanaest", "trideset", "četrdeset pet"]));
    assert_eq!(n.convert_numbers("9:05"), parts(&["devet", "nula pet"]));
    assert_eq!(n.convert_numbers("23:59"), parts(&["dvadeset tri", "pedeset devet"]));
    assert_eq!(n.convert_numbers("24:00"), parts(&["dvadeset četiri", "nula nula"]));
    assert_eq!(
        n.convert_numbers("Sastanak je u 12:30 u uredu."),
        parts(&["Sastanak je u dvanaest", "trideset u uredu."])
    );
    assert_eq!(n.convert_numbers("u 8.30"), parts(&["u osam", "trideset"]));
    assert_eq!(n.convert_numbers("od 8:30 do 16:00"), parts(&["od osam", "trideset do šesnaest", "nula nula"]));
    // Written together or with spaces, a date is the same date
    let date = parts(&["desetog", "jedanaestog", "dvije tisuće dvadeset šeste."]);
    assert_eq!(n.convert_numbers("10.11.2026."), date);
    assert_eq!(n.convert_numbers("10. 11. 2026."), date);
    assert_eq!(
        n.convert_numbers("Danas je 10.11.2026."),
        parts(&["Danas je deseti", "jedanaesti", "dvije tisuće dvadeset šeste."])
    );
    assert_eq!(n.convert_numbers("5.3."), parts(&["petog", "trećeg."]));
    assert_eq!(n.convert_numbers("5. 3."), parts(&["petog", "trećeg."]));
    // The digit mode reads a time and a date as the whole-number mode does
    assert_eq!(n.convert_digits("12:30"), parts(&["dvanaest", "trideset"]));
    assert_eq!(n.convert_digits("10.11.2026."), date);
    // What is no time and no date has no pause
    for text in ["3.14", "192.168.1.1", "7. listopada 2026.", "1.000.000"] {
        assert!(!n.convert_numbers(text).contains(MINOR_BREAK_MARK), "{text}");
    }

    assert_eq!(numbers(Serbian, "10.11.2026."), parts(&["desetog", "jedanaestog", "dve hiljade dvadeset šeste."]));
    assert_eq!(numbers(Slovenian, "12:30"), parts(&["dvanajst", "trideset"]));
    assert_eq!(numbers(Slovenian, "ob 17:00"), "ob sedemnajstih");
    assert_eq!(numbers(Slovenian, "10.11.2026"), parts(&["desetega", "enajstega", "dva tisoč šestindvajset"]));
    assert_eq!(numbers(Slovenian, "7. 10."), parts(&["sedmega", "desetega."]));
}

/// Dates the converter misread until November 2026, found while the pauses
/// were added: the period after a year ended the sentence in the middle of
/// one, leading zeros and ranges of dates were read digit by digit or with the
/// period by name.
#[test]
fn numeric_dates_inside_a_sentence_with_leading_zeros_and_in_ranges() {
    let n = NumberReader::new(Croatian);
    let y2026 = "dvije tisuće dvadeset šeste";
    let date = |end: &str| parts(&["desetog", "jedanaestog", &format!("{y2026}{end}")]);
    // The period after the year is the ordinal's before a lowercase word
    assert_eq!(n.convert_numbers("10.11.2026. godine"), date(" godine"));
    assert_eq!(n.convert_numbers("10. 11. 2026. godine"), date(" godine"));
    assert_eq!(
        n.convert_numbers("Rođen je 10.11.1985. u Zagrebu."),
        parts(&["Rođen je desetog", "jedanaestog", "tisuću devetsto osamdeset pete u Zagrebu."])
    );
    // (glued to the word, as a screen reader glues the parts of a label: set off twice, like "7.listopada")
    assert_eq!(n.convert_numbers("10.11.2026.godine"), date("  godine"));
    assert_eq!(
        n.convert_numbers("od 1.12.2026. do 5.12.2026."),
        parts(&["od prvog", "dvanaestog", &format!("{y2026} do petog"), "dvanaestog", &format!("{y2026}.")])
    );
    // ... and the sentence's before a capital, a number or the end
    assert_eq!(
        n.convert_numbers("Došao je 10.11.2026. Zatim je otišao."),
        parts(&["Došao je desetog", "jedanaestog", &format!("{y2026}. Zatim je otišao.")])
    );
    assert_eq!(
        n.convert_numbers("10.11.2026. 12:30"),
        parts(&["desetog", "jedanaestog", &format!("{y2026}. dvanaest"), "trideset"])
    );
    // Leading zeros
    assert_eq!(n.convert_numbers("05.03."), parts(&["petog", "trećeg."]));
    assert_eq!(n.convert_numbers("05. 03."), parts(&["petog", "trećeg."]));
    assert_eq!(n.convert_numbers("07.10.2026."), parts(&["sedmog", "desetog", &format!("{y2026}.")]));
    assert_eq!(n.convert_numbers("Danas je 07.10.2026."), parts(&["Danas je sedmi", "deseti", &format!("{y2026}.")]));
    assert_eq!(n.convert_numbers("u 08.30"), parts(&["u osam", "trideset"]));
    assert_eq!(n.convert_numbers("007"), "nula nula sedam");
    assert_eq!(n.convert_numbers("verzija 05.03"), "verzija nula pet\u{2024}nula tri");
    assert_eq!(n.convert_numbers("05.000"), "nula pet\u{2024}nula nula nula");
    // Ranges of dates; an enumeration of ordinals stays one
    let range = parts(&["od prvog", "dvanaestog do petog", "dvanaestog."]);
    assert_eq!(n.convert_numbers("od 1.12. do 5.12."), range);
    assert_eq!(n.convert_numbers("od 1. 12. do 5. 12."), range);
    assert_eq!(n.convert_numbers("od 01.12. do 05.12."), range);
    assert_eq!(n.convert_numbers("7. 10. i 8. 10."), parts(&["sedmog", "desetog i osmog", "desetog."]));
    assert_eq!(n.convert_numbers("1. 2. i 3. mjesto"), "jedan. drugo i treće mjesto");
    assert_eq!(n.convert_numbers("u 7. i 8. razredu"), "u sedmom i osmom razredu");
    // A hyphen after an ordinal's period stands for the dash
    assert_eq!(n.convert_numbers("10.-15.11.2026."), n.convert_numbers("10.\u{2013}15.11.2026."));
    assert_eq!(
        n.convert_numbers("10.-15.11.2026."),
        parts(&["desetog do petnaestog", "jedanaestog", &format!("{y2026}.")])
    );
    assert_eq!(n.convert_numbers("3.-4. mjesto"), "treće do četvrto mjesto");
    assert_eq!(n.convert_numbers("1991.-2000."), n.convert_numbers("1991.\u{2013}2000."));
    assert_eq!(n.convert_numbers("2-3 dana"), "dva do tri dana");
    assert_eq!(n.convert_numbers("T-2"), "T-dva");

    assert_eq!(numbers(Slovenian, "05.03."), parts(&["petega", "tretjega."]));
    let range = parts(&["od prvega", "dvanajstega do petega", "dvanajstega."]);
    assert_eq!(numbers(Slovenian, "od 1.12. do 5.12."), range);
    assert_eq!(numbers(Slovenian, "od 1. 12. do 5. 12."), range);
    assert_eq!(numbers(Slovenian, "1. 2. in 3. mesto"), "ena. drugo in tretje mesto");
    // Danes je 16. 4. 2026 names the day, the nominative; Danes smo 16. 4.
    // 2026 and a date something happens on, the genitive (a listener's report
    // of 2026-11-17), written together or apart
    let named = parts(&["Danes je šestnajsti", "četrti", "dva tisoč šestindvajset."]);
    assert_eq!(numbers(Slovenian, "Danes je 16.4.2026."), named);
    assert_eq!(numbers(Slovenian, "Danes je 16. 4. 2026."), named);
    assert_eq!(numbers(Slovenian, "Danes je 16.4."), parts(&["Danes je šestnajsti", "četrti."]));
    assert_eq!(numbers(Slovenian, "Danes je 05.03."), parts(&["Danes je peti", "tretji."]));
    assert_eq!(numbers(Slovenian, "Jutri bo 17. 4."), parts(&["Jutri bo sedemnajsti", "četrti."]));
    assert_eq!(numbers(Slovenian, "Včeraj je bil 15.4."), parts(&["Včeraj je bil petnajsti", "četrti."]));
    assert_eq!(
        numbers(Slovenian, "Danes smo 16.4.2026."),
        parts(&["Danes smo šestnajstega", "četrtega", "dva tisoč šestindvajset."])
    );
    assert_eq!(
        numbers(Slovenian, "Rodil se je 16.4.2026."),
        parts(&["Rodil se je šestnajstega", "četrtega", "dva tisoč šestindvajset."])
    );
    assert_eq!(
        numbers(Slovenian, "od 2.11.2026 do 5.11.2026."),
        parts(&[
            "od drugega",
            "enajstega",
            "dva tisoč šestindvajset do petega",
            "enajstega",
            "dva tisoč šestindvajset."
        ])
    );
    // Slovenian writes no period after the year; one that is there ends the sentence
    assert_eq!(
        numbers(Slovenian, "7. 10. 2026. leta"),
        parts(&["sedmega", "desetega", "dva tisoč šestindvajset. leta"])
    );
}

#[test]
fn a_cells_address_is_set_off_from_the_cells_contents() {
    let n = NumberReader::new(Croatian);
    let item = item();
    assert_eq!(n.convert_numbers("Marjan A17"), format!("Marjan{item}A{CODE} sedamnaest"));
    assert_eq!(n.convert_numbers("Marjan   A17  "), format!("Marjan{item}A{CODE} sedamnaest  "));
    assert_eq!(n.convert_numbers("Ukupno B2"), format!("Ukupno{item}B{CODE} dva"));
    assert_eq!(n.convert_numbers("1250 C3"), format!("tisuću dvjesto pedeset{item}C{CODE} tri"));
    assert_eq!(n.convert_numbers("Marjan AB12"), format!("Marjan{item}AB{CODE} dvanaest"));
    assert_eq!(n.convert_numbers("\"Marjan\" A17"), format!("\"Marjan\"{item}A{CODE} sedamnaest"));
    // The address first: no pause before a word, one before a number (A20 with a 5 in it is not A25)
    assert_eq!(n.convert_numbers("A17 Marjan"), format!("A{CODE} sedamnaest Marjan"));
    assert_eq!(n.convert_numbers("A20 5"), format!("A{CODE} dvadeset{item}pet"));
    assert_eq!(n.convert_numbers("A1 B2"), format!("A{CODE} jedan{item}B{CODE} dva"));
    // No pause at the head of a clause, after a preposition or conjunction, in a range or a formula
    assert_eq!(n.convert_numbers("A17"), format!("A{CODE} sedamnaest"));
    assert_eq!(n.convert_numbers("Marjan, A17"), format!("Marjan, A{CODE} sedamnaest"));
    assert!(!n.convert_numbers("10.11.2026. A17").contains(&format!("{item}A")));
    assert_eq!(n.convert_numbers("od A1 do B5"), format!("od A{CODE} jedan do B{CODE} pet"));
    assert_eq!(n.convert_numbers("u A1 i B2"), format!("u A{CODE} jedan i B{CODE} dva"));
    assert_eq!(n.convert_numbers("У A1"), format!("У A{CODE} jedan"));
    assert_eq!(n.convert_numbers("A1:B5"), format!("A{CODE} jedan:B{CODE} pet"));
    assert_eq!(n.convert_numbers("=A1+B2"), format!("=A{CODE} jedan+B{CODE} dva"));
    // A designation inside a longer one keeps its letters as letters but has no pause
    assert_eq!(n.convert_numbers("papir A4-format"), format!("papir A{CODE} četiri-format"));
    assert_eq!(n.convert_numbers("voda H2O"), format!("voda H{CODE} dva O"));
    // Not designations: small letters, three letters, the second half of a longer
    // name, a time or a decimal after the letters, a leading zero
    for text in ["u20:03", "5kg", "TOP10", "HRT1", "R2-D2", "PS/2", "U20:03", "V1.5", "A01", "Marjan a17"] {
        let marks = n.convert_numbers(text).matches(CODE).count();
        assert_eq!(marks, usize::from(text == "R2-D2"), "{text}"); // R2 is one; -D2 is not
    }
    // Nor has one in the middle of a sentence, or the formula of a gas (the maintainer,
    // 2026-12-30: a pause between plin and CO2)
    for text in [
        "Gledam utrku F1 na HRT2",
        "Plin CO2 je nevidljiv",
        "Uzmi vitamin B12, svaki dan",
        "Plin CO2",
        "Papir A4 je bijel.",
    ] {
        assert!(!n.convert_numbers(text).contains(&item), "{text}");
    }

    // NVDA in Excel says the address as two words, each item followed by two
    // spaces and joined by the driver with a third (the driver's log,
    // November 2026: 'Marijan  ' and 'A 3  '): the same address
    assert_eq!(n.convert_numbers("Marijan   A 3  "), format!("Marijan{item}A{CODE} tri  "));
    assert_eq!(n.convert_numbers("Ivan   A 4  "), format!("Ivan{item}A{CODE} četiri  "));
    assert_eq!(n.convert_numbers("A 5  "), format!("A{CODE} pet  "));
    assert_eq!(n.convert_numbers("A 5"), format!("A{CODE} pet"));
    assert_eq!(n.convert_numbers("1250   C 3  "), format!("tisuću dvjesto pedeset{item}C{CODE} tri  "));
    assert_eq!(n.convert_numbers("Marijan   AB 12  "), format!("Marijan{item}AB{CODE} dvanaest  "));
    assert_eq!(n.convert_numbers("Marijan   A 3  odabrano  "), format!("Marijan{item}A{CODE} tri  odabrano  "));
    assert_eq!(
        n.convert_numbers("Marijan A 3\nIvan A 4"),
        format!("Marijan{item}A{CODE} tri\nIvan{item}A{CODE} četiri")
    );
    assert_eq!(n.convert_digits("Marijan   A 17  "), format!("Marijan{item}A{CODE} jedan sedam  "));
    // Written apart inside a sentence the letters are the words they spell
    for text in [
        "U 5 sati dolazim",
        "A 3 su došla",
        "Dolazim u 5",
        "Idem na 5 dana",
        "NA 5 mjesta",
        "U 5.",
        "U 5, a ne u 6",
        "DOLAZIM U 5",
        "A  5",
        "A 05",
        "ABC 5",
        "a 5  ",
        "U 5 sati  ",
    ] {
        assert!(!n.convert_numbers(text).contains(CODE), "{text}");
        assert!(!n.convert_numbers(text).contains(&item), "{text}");
        assert!(!n.convert_digits(text).contains(CODE), "{text}");
    }

    // The digit mode: the same marks, and the digits set off from the letters
    assert_eq!(n.convert_digits("Marjan A17"), format!("Marjan{item}A{CODE} jedan sedam"));
    assert_eq!(n.convert_digits("COVID19"), "COVID jedan devet");
    assert_eq!(n.convert_digits("u20:03"), parts(&["u dvadeset", "nula tri"]));

    assert_eq!(numbers(Slovenian, "Marjan A2"), format!("Marjan{item}A{CODE} dva"));
    assert_eq!(numbers(Slovenian, "v A1"), format!("v A{CODE} ena"));
}

/// Arbitrary text never panics: positions past the end, characters cut by
/// the separators the converter looks for, signs with nothing around them.
#[test]
fn any_text_is_safe() {
    let pieces = [
        "",
        "0",
        "1",
        "2",
        "5",
        "7",
        "12",
        "24",
        "007",
        "2026",
        "385911234567",
        ".",
        ",",
        ":",
        "-",
        "–",
        "−",
        "+",
        "(",
        ")",
        "/",
        " ",
        "\u{a0}",
        "\u{2009}",
        "\n",
        "€",
        "$",
        "%",
        "°",
        "°C",
        "EUR",
        "x",
        "×",
        "h",
        "A",
        "AB",
        "š",
        "Ž",
        "ob",
        "do",
        "od",
        "je",
        "u",
        "s",
        "plus",
        "плус",
        "ura",
        "leta",
        "godine",
        "krat",
        "letni",
        "’",
        "'",
        "\0",
        "\u{FDD0}",
        "😀",
    ];
    for language in Language::ALL {
        let n = NumberReader::new(language);
        for (a, b) in pieces.iter().flat_map(|a| pieces.iter().map(move |b| (a, b))) {
            for c in ["", "5", ". ", " leta", "€", "-3 dni", ".10. in"] {
                let text = format!("{a}{b}{c}");
                n.convert_numbers(&text);
                n.convert_digits(&text);
                n.convert_numbers(&format!("{a} {b}{c} 3. 4."));
            }
        }
        let long = "9".repeat(400);
        assert!(!n.convert_numbers(&long).is_empty());
        n.convert_numbers(&format!("{long}.{long},{long} 1.{long}.2026 {long}:30"));
    }
}

/// Every written form of 18 November 2026 that is read as the dotted one.
const DATE_FORMS: [&str; 15] = [
    "18.11.2026",
    "18. 11. 2026",
    "18/11/2026",
    "18-11-2026",
    "18\u{2011}11\u{2011}2026",
    "2026-11-18",
    "2026/11/18",
    "2026.11.18",
    "11/18/2026",
    "18.XI.2026",
    "18. XI. 2026",
    "18/XI/2026",
    "18-XI-2026",
    "18.\u{A0}11.\u{A0}2026",
    "18.\u{202F}11.\u{2009}2026",
];

/// A date in every written form is read as the dotted one (a listener's
/// report of 2026-11-18): slashes, hyphens, the year first as in ISO 8601,
/// the month first where the second number is no month, a Roman month,
/// typeset spaces after the periods; and what only looks like one is left.
/// In all four languages alike (Slovenian, Serbian and Bosnian were checked
/// for six of the forms until 2026-11-23).
#[test]
fn a_date_is_read_in_every_written_form() {
    let n = NumberReader::new(Croatian);
    let date = parts(&["osamnaestog", "jedanaestog", "dvije tisuće dvadeset šeste"]);
    for text in DATE_FORMS {
        assert_eq!(n.convert_numbers(text), date, "{text}");
        assert_eq!(n.convert_digits(text), date, "{text}");
        // The period after the year, the sentence around the date
        assert_eq!(n.convert_numbers(&format!("{text}.")), format!("{date}."), "{text}.");
        assert_eq!(
            n.convert_numbers(&format!("Danas je {text}.")),
            parts(&["Danas je osamnaesti", "jedanaesti", "dvije tisuće dvadeset šeste."]),
            "{text}"
        );
        assert_eq!(n.convert_numbers(&format!("Rođen je {text} u Zagrebu")), format!("Rođen je {date} u Zagrebu"));
    }
    // Leading zeros, which the telephone numbers took, and a two-digit year
    let born = parts(&["petog", "trećeg", "tisuću devetsto osamdeset pete"]);
    for text in ["05.03.1985", "05/03/1985", "05-03-1985", "1985-03-05", "5/3/1985", "05.III.1985"] {
        assert_eq!(n.convert_numbers(text), born, "{text}");
    }
    assert_eq!(n.convert_numbers("18/11/26"), parts(&["osamnaestog", "jedanaestog", "dvadeset šeste"]));
    assert_eq!(n.convert_numbers("18. XI. 26."), parts(&["osamnaestog", "jedanaestog", "dvadeset šeste."]));
    // The time of ISO 8601, and a time after a date
    assert_eq!(n.convert_numbers("2026-11-18T10:30"), format!("{date} {}", parts(&["deset", "trideset"])),);
    assert_eq!(n.convert_numbers("18/11/2026 10:30"), format!("{date} {}", parts(&["deset", "trideset"])));
    // A day and a month with typeset spaces
    assert_eq!(n.convert_numbers("5.\u{A0}3."), parts(&["petog", "trećeg."]));

    // The other languages, every form
    let slovenian = parts(&["osemnajstega", "enajstega", "dva tisoč šestindvajset"]);
    for (language, date) in [
        (Serbian, parts(&["osamnaestog", "jedanaestog", "dve hiljade dvadeset šeste"])),
        (Bosnian, parts(&["osamnaestog", "jedanaestog", "dvije hiljade dvadeset šeste"])),
        (Slovenian, slovenian.clone()),
    ] {
        let today = if language == Slovenian { "Danes je" } else { "Danas je" };
        let dotted_sentence = numbers(language, &format!("{today} 18.11.2026."));
        for text in DATE_FORMS {
            assert_eq!(numbers(language, text), date, "{language:?}: {text}");
            assert_eq!(digits(language, text), date, "{language:?}: {text}");
            assert_eq!(numbers(language, &format!("{text}.")), format!("{date}."), "{language:?}: {text}.");
            assert_eq!(numbers(language, &format!("{today} {text}.")), dotted_sentence, "{language:?}: {text}");
        }
    }
    for text in DATE_FORMS {
        assert_eq!(
            numbers(Slovenian, &format!("Danes je {text}")),
            parts(&["Danes je osemnajsti", "enajsti", "dva tisoč šestindvajset"]),
            "{text}"
        );
        // The sentence of the report of 2026-11-23
        assert_eq!(
            numbers(Slovenian, &format!("Rojen je {text} v Ljubljani.")),
            format!("Rojen je {slovenian} v Ljubljani."),
            "{text}"
        );
    }
    // Slovenian: leading zeros, a two-digit year, the time of ISO 8601 and
    // a day and a month with typeset spaces are read as their dotted forms
    let dotted = |text| numbers(Slovenian, text);
    assert!(dotted("5.3.1985").contains(MINOR_BREAK_MARK));
    for text in ["05.03.1985", "05/03/1985", "05-03-1985", "1985-03-05", "5/3/1985", "05.III.1985"] {
        assert_eq!(dotted(text), dotted("5.3.1985"), "{text}");
    }
    assert_eq!(dotted("18/11/26"), dotted("18.11.26"));
    assert_eq!(dotted("18. XI. 26"), dotted("18. 11. 26"));
    assert_eq!(dotted("2026-11-18T10:30"), format!("{slovenian} {}", dotted("10:30")));
    assert_eq!(dotted("5.\u{A0}3."), dotted("5. 3."));
    // Slovenian: the day a sentence names, with a leading zero too
    assert_eq!(
        numbers(Slovenian, "Danes je 07.10.2026"),
        parts(&["Danes je sedmi", "deseti", "dva tisoč šestindvajset"])
    );
    assert_eq!(
        numbers(Slovenian, "Rodil se je 07.10.2026"),
        parts(&["Rodil se je sedmega", "desetega", "dva tisoč šestindvajset"])
    );

    // The year after a month's name is the ordinal of "godine"
    assert_eq!(n.convert_numbers("7. listopada 2026."), "sedmog listopada dvije tisuće dvadeset šeste.");
    assert_eq!(n.convert_numbers("7. listopada 2026"), "sedmog listopada dvije tisuće dvadeset šeste");
    assert_eq!(n.convert_numbers("7. listopada 2026. godine"), "sedmog listopada dvije tisuće dvadeset šeste godine");
    assert_eq!(
        n.convert_numbers("Rođen je 7. listopada 1985. u Zagrebu"),
        "Rođen je sedmog listopada tisuću devetsto osamdeset pete u Zagrebu"
    );
    assert_eq!(numbers(Serbian, "18. novembra 2026."), "osamnaestog novembra dve hiljade dvadeset šeste.");
    assert_eq!(numbers(Bosnian, "18. novembra 2026."), "osamnaestog novembra dvije hiljade dvadeset šeste.");
    assert_eq!(numbers(Slovenian, "18. novembra 2026"), "osemnajstega novembra dva tisoč šestindvajset");

    // No dates: fractions, ranges, scores, versions, addresses, telephone
    // numbers, numbers glued to more
    for text in [
        "1/2",
        "24/7",
        "50/50",
        "PS/2",
        "10-15",
        "2-3 dana",
        "716-844",
        "10-12-14",
        "1/2/2026/3",
        "2026-11-18-4",
        "32/11/2026",
        "18/13/2026",
        "13/13/2026",
        "2026-13-18",
        "18/11/202",
        "3.14",
        "192.168.1.1",
        "10.10.10.10",
        "verzija 1.12.10.3",
        "1.000.000",
        "A18/11/2026",
        "18/11/2026a",
        "1. I. Kant",
        "5. V.",
    ] {
        assert!(!n.convert_numbers(text).contains(MINOR_BREAK_MARK), "{text}: {}", n.convert_numbers(text));
    }
    assert_eq!(n.convert_numbers("tel. 05-03-1985"), n.convert_numbers("tel. 05 03 1985"));
    assert!(!numbers(Slovenian, "10.10.10.10").contains(MINOR_BREAK_MARK));
}

/// A period between digits that the NVDA add-on carried past NVDA's
/// Slovenian symbol table as a one dot leader is a period again, and so is one
/// behind a number, where NVDA makes a blank of the quotation mark that closes
/// („do 18.2.“, ISSUES.md I-281); a dot leader anywhere else is left (the
/// number converter writes it between words).
#[test]
fn a_one_dot_leader_between_digits_is_a_period() {
    use super::restore_carried_signs as restore;
    let c = super::DOT_LEADER;
    for (carried, written) in [
        (format!("18{c}11{c}2026"), "18.11.2026".to_owned()),
        (format!("Rojen je 18{c}11{c}2026 v Ljubljani."), "Rojen je 18.11.2026 v Ljubljani.".to_owned()),
        (format!("3{c}14"), "3.14".to_owned()),
        (format!("192{c}168{c}1{c}1"), "192.168.1.1".to_owned()),
        (format!("ob 8{c}30"), "ob 8.30".to_owned()),
        (format!("1{c}5{c}"), "1.5.".to_owned()),
        (format!("3{c}  4"), "3.  4".to_owned()),
    ] {
        assert_eq!(restore(&carried), written, "{carried}");
    }
    for text in [format!("{c}5"), format!("a{c} 5"), format!("a{c}5"), format!("tri{c}četrnaest"), "3.14".into()] {
        assert_eq!(restore(&text), text);
    }
    assert!(matches!(restore("18.11.2026"), std::borrow::Cow::Borrowed(_)));
}

/// The other signs the NVDA add-on carries past NVDA's symbol tables
/// (`_signs.py`): the text is again what the page says (ISSUES.md I-195, I-196).
#[test]
fn the_carried_signs_of_a_number_are_themselves_again() {
    use super::restore_carried_signs as restore;
    for (carried, written) in [
        ("1\u{2024}, 2. i 3. razred", "1., 2. i 3. razred"),
        ("školska godina 2023\u{2024}\u{FF0F}2024.", "školska godina 2023./2024."),
        ("u sezoni 2020\u{FF0F}21. igrao je", "u sezoni 2020/21. igrao je"),
        ("5\u{2E33}a\u{FF0F}5\u{2E33}b razred", "5.a/5.b razred"),
        ("1\u{FF0F}2 žličice", "1/2 žličice"),
        ("10\u{2024}\u{2011}15. svibnja", "10.-15. svibnja"),
        ("10\u{2024}- 15. svibnja", "10.- 15. svibnja"),
        ("5\u{2024}–7. 10. 2026.", "5.–7. 10. 2026."),
        ("8\u{2024}- €", "8.- €"),
        ("10\u{FF05}\u{2011}20\u{FF05}", "10%-20%"),
        ("5 \u{FF05}\u{2010}10 \u{FF05}", "5 %-10 %"),
        ("od 10 \u{FF05} - 20 \u{FF05}", "od 10 % - 20 %"),
        ("Popust od 20\u{FF05} - 49,99 €", "Popust od 20% - 49,99 €"),
        ("70\u{FF05}-tni alkohol", "70%-tni alkohol"),
        ("5 \u{FF05}-na raztopina", "5 %-na raztopina"),
        ("20 \u{2E30}C", "20 °C"),
        ("20 \u{02DA}C", "20 °C"),
        ("17\u{2E30}–19\u{2E30}C", "17°–19°C"),
        ("5\u{2E30}\u{2011}10\u{2E30}", "5°-10°"),
        ("€\u{2011}30", "€-30"),
        ("2\u{066B}5 kg", "2,5 kg"),
        ("7\u{2E33}listopada", "7.listopada"),
        ("I\u{2024}, II. i III. razred", "I., II. i III. razred"),
        ("XIX\u{2024}\u{FF0F}XX. stoljeće", "XIX./XX. stoljeće"),
        ("I\u{FF0F}II razred", "I/II razred"),
        ("XVI\u{2024}-XVII. stoljeće", "XVI.-XVII. stoljeće"),
        ("I\u{2024}–IV. razred", "I.–IV. razred"),
        ("u 18. st\u{2024}, kada", "u 18. st., kada"),
        ("u XIX. stolj\u{2024}; ako", "u XIX. stolj.; ako"),
        ("у 18. ст\u{2024}, када", "у 18. ст., када"),
        ("u članku 5\u{2024}; ako", "u članku 5.; ako"),
        ("el 1\u{2E33}º piso, la 2\u{2E33}ª vez", "el 1.º piso, la 2.ª vez"),
        ("„Vidimo se 18.2\u{2024}“", "„Vidimo se 18.2.“"),
        ("»članak 5\u{2024}« i II\u{2024}«", "»članak 5.« i II.«"),
        ("[članak 5\u{2024}] 1990\u{2024}? 1991\u{2024}!", "[članak 5.] 1990.? 1991.!"),
        // NVDA made a blank of the quotation mark that ends there, and it comes back
        (" Vidimo se 18.2\u{2E33}  i", " Vidimo se 18.2.“  i"),
        ("„Imam ih 5\u{2E33}“ rekao je", "„Imam ih 5.““ rekao je"),
        (" Ivan Pavao II\u{2E33} ", " Ivan Pavao II.“ "),
        ("u 18. st\u{2024}", "u 18. st."),
        ("5\u{2E33}а\u{FF0F}5\u{2E33}б разред", "5.а/5.б разред"),
        ("70\u{FF05}-тни алкохол", "70%-тни алкохол"),
        ("Prema članku 5\u{2E33}Zakona o radu", "Prema članku 5.Zakona o radu"),
        // The period of a file name is not spoken with the punctuation off
        ("Račun 125\u{2E33}pdf", "Račun 125 pdf"),
        ("Račun 125\u{2024}pdf", "Račun 125 pdf"),
        ("1\u{2E33}mp3", "1 mp3"),
        ("7\u{2E33}listopada, 125\u{2E33}pdf, 8\u{2E33}listopada", "7.listopada, 125 pdf, 8.listopada"),
        // Behind NVDA's Unicode normalization (NFKC), which leaves the ring
        // point and the raised dot as they are (I-198)
        ("1., 2. i 3. razred 2023./2024.", "1., 2. i 3. razred 2023./2024."),
        ("10.\u{2010}15. svibnja, 10%\u{2010}20%", "10.-15. svibnja, 10%-20%"),
        ("5\u{2E30}\u{2010}10\u{2E30}, 5\u{2E33}a/5\u{2E33}b", "5°-10°, 5.a/5.b"),
    ] {
        assert_eq!(restore(carried), written, "{carried}");
    }
    // Signs of a text of its own
    for text in [
        "a\u{FF0F}b",
        "C\u{2024}, B",
        "kost\u{2024}, B",
        "Uvod 1\u{2024}\u{2024}\u{2024}5",
        "\u{FF0F}5",
        "sto\u{FF05}",
        "\u{02DA}C",
        "\u{2E30}C",
        "a\u{2E33}b",
        "web\u{2011}stranica",
        "MPEG\u{2011}4",
        "a\u{066B}5",
    ] {
        assert_eq!(restore(text), text);
    }
}

/// The fraction behind a number, which NVDA would name by itself (jedan jedna polovina), and
/// what Speech Dispatcher makes of it (ISSUES.md I-275).
#[test]
fn a_fraction_behind_a_number_stays_with_it() {
    use super::restore_carried_signs as restore;
    for text in ["1\u{2E31}1\u{FF0F}2 šalicu", "1\u{2E31}1/2 šalicu", "11\u{2044}2 šalicu"] {
        assert_eq!(restore(text), "1½ šalicu", "{text}");
        assert_eq!(numbers(Croatian, &restore(&format!("Dodaj {text} šećera"))), "Dodaj jednu i pol šalicu šećera");
    }
    assert_eq!(restore("7\u{2024}, 1\u{2E31}3\u{FF0F}4 kg"), "7., 1¾ kg");
}

/// Behind the quotation mark that NVDA made a blank of the sentence goes on, and the number
/// before it counts nothing there: rekao je Ivan was the noun of the fifth (ISSUES.md I-281).
#[test]
fn a_number_at_the_end_of_a_quotation() {
    use super::restore_carried_signs as restore;
    for (language, page, carried) in [
        (Croatian, "„Imam ih 5.“ rekao je Ivan", " Imam ih 5\u{2E33}  rekao je Ivan"),
        (Croatian, "„Kupio sam 2.“ dodaje Marko", " Kupio sam 2\u{2E33}  dodaje Marko"),
        (Croatian, "„Stigli smo u 2026.“ piše", " Stigli smo u 2026\u{2E33}  piše"),
        (Croatian, "Ukupno [5.] redak", "Ukupno [5\u{2E33}  redak"),
        (Croatian, "Odjel „VI.“ radi", "Odjel  VI\u{2E33}  radi"),
        (Serbian, "„Било је 18.2.“ каже", " Било је 18.2\u{2E33}  каже"),
        (Slovenian, "„Imam jih 5.“ pravi Ana", " Imam jih 5\u{2E33}  pravi Ana"),
    ] {
        let words = |text: &str| {
            let read = numbers(language, text).replace(['„', '“', '[', ']'], " ");
            read.split_whitespace().collect::<Vec<_>>().join(" ")
        };
        assert_eq!(words(&restore(carried)), words(page), "{language:?} {page}");
    }
}

/// The names of programs a dictionary has rewritten are names of programs still
/// (ISSUES.md I-193): the numbers behind them are read as behind the name itself.
#[test]
fn a_version_behind_a_rewritten_name_is_no_date() {
    use super::versioned_programs;
    let rewrite = |text: &str| {
        let renamed = [("iOS", "AjOEs"), ("Windows", "Vindous"), ("Claude", "Klod"), ("VoiceOver", "Vojs Over")];
        renamed.iter().fold(text.to_owned(), |text, (name, sound)| text.replace(name, sound))
    };
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        let n = NumberReader::new(language);
        for text in [
            "Koristim iOS 18.2.",
            "Koristim Windows 8.1.",
            "Radi na Windowsu 8.1. Vidimo se 18.2.",
            "u iOS-u 18.2. radi",
            "Claude 4.5. i VoiceOver 5.3.",
            "iOS 18.2. i iOS 18.3.",
            "Rođen je 5.3. u Zagrebu",
            "verzija 18.2.2026.",
            "Windows 10, 5.3.",
        ] {
            let programs = versioned_programs(text, rewrite);
            for (read, plain) in [
                (n.convert_numbers_with(&rewrite(text), &programs), n.convert_numbers(text)),
                (n.convert_digits_with(&rewrite(text), &programs), n.convert_digits(text)),
            ] {
                assert_eq!(read, rewrite(&plain), "{language:?}: {text}");
            }
        }
    }
    // Only the names that were rewritten, each once, and only before a version
    assert_eq!(versioned_programs("iOS 18.2. i iOS 18.3., iOS 18, Firefox 5.3.", rewrite), ["AjOEs"]);
    assert!(versioned_programs("Koristim Windows 10 i iOS 18.", rewrite).is_empty());
}

/// ISSUES.md I-194: a period, a comma or a colon behind the hour ends the
/// phrase as the end of the text does. SP 2001 *pét*: priti ob petih |ob 5h|.
#[test]
fn a_slovenian_hour_before_a_punctuation_mark() {
    assert_slovenian(&[
        ("Pridem ob 5.", "Pridem ob petih."),
        ("Dobimo se ob 1.", "Dobimo se ob enih."),
        ("Pridem ob 5, prav?", "Pridem ob petih, prav?"),
        ("Pridem ob 5. Prinesi kruh.", "Pridem ob petih. Prinesi kruh."),
        ("Ob 13: kosilo", "Ob trinajstih: kosilo"),
        ("(pridem ob 5.)", "(pridem ob petih.)"),
        ("„Pridem ob 5.“", "„Pridem ob petih.“"),
        ("Pridem ob 5...", "Pridem ob petih..."),
        ("Pridem ob 5.\nna kosilo", "Pridem ob petih.\nna kosilo"),
        // As before
        ("Pridem ob 5", "Pridem ob petih"),
        ("ob 5. uri", "ob peti uri"),
        ("ob 5. minuti", "ob peti minuti"),
        ("ob 10. obletnici", "ob deseti obletnici"),
        ("ob 5, 6 in 7", &numbers(Slovenian, "ob 5, 6 in 7")),
    ]);
    assert!(numbers(Slovenian, "ob 5.30").contains("petih"));
}

/// A Slovenian listener's report of 2026-11-24: a whole hour before uri is
/// the ordinal (Sestanek bo ob 10:00 uri: ob deseti uri, not ob desetih uri),
/// without uri the locative of the cardinal (Sestanek bo ob 11:00: ob
/// enajstih). SSKJ² úra "sonce vzide ob peti uri [5. uri] in dvajset minut",
/// "vstajati pred šesto (uro)", "med tretjo in četrto (uro)"; SP 2001
/// sedemnájsti "oditi ob ~i uri", úra "ob dvajseti ~i in dvajset minut
/// ‹20.20›"; the Jezikovna svetovalnica on the minutes, which stay in the
/// nominative (ob enajsti uri in dve minuti).
#[test]
fn slovenian_listeners_report_of_2026_11_24_whole_hours_before_uri() {
    for (text, expected) in [
        // The listener's sentences
        ("Sestanek bo ob 10:00 uri.", "Sestanek bo ob deseti uri."),
        ("Pridi ob 17:00 uri.", "Pridi ob sedemnajsti uri."),
        (
            "Nisi prišel ob 19:00 uri, kot sva bila dogovorjena.",
            "Nisi prišel ob devetnajsti uri, kot sva bila dogovorjena.",
        ),
        ("Sestanek bo ob 11:00.", "Sestanek bo ob enajstih."),
        ("Ne morem priti ob 13:00.", "Ne morem priti ob trinajstih."),
        // The same hour written otherwise
        ("ob 10.00 uri", "ob deseti uri"),
        ("ob 10 uri", "ob deseti uri"),
        ("ob 10 minuti", "ob deseti minuti"),
        ("ob 1:00 uri", "ob prvi uri"),
        ("ob 2:00 uri", "ob drugi uri"),
        ("ob 24:00 uri", "ob štiriindvajseti uri"),
        // A leading zero, as digital clocks write the hour
        ("ob 08:00 uri", "ob osmi uri"),
        ("ob 08:00", "ob osmih"),
        ("ob 05:07 uri", "ob peti uri in sedem minut"),
        ("od 08:00 do 16:00 ure", "od osme do šestnajste ure"),
        // The other cases of ura
        ("do 17:00 ure", "do sedemnajste ure"),
        ("pred 10:00 uro", "pred deseto uro"),
        ("po 10:00 uri", "po deseti uri"),
        ("okoli 10.00 ure", "okoli desete ure"),
        // Two hours joined before ura
        ("od 8:00 do 16:00 ure", "od osme do šestnajste ure"),
        ("od 8.00 do 16.00 ure", "od osme do šestnajste ure"),
        ("8:00–16:00 ure", "osme do šestnajste ure"),
        ("ob 10:00 in 11:00 uri", "ob deseti in enajsti uri"),
        ("med 8:00 in 10:00 uro", "med osmo in deseto uro"),
        // An hour with minutes before ura: the ura before the minutes
        ("ob 10:30 uri", "ob deseti uri in trideset minut"),
        ("ob 11:02 uri", "ob enajsti uri in dve minuti"),
        ("ob 10:01 uri", "ob deseti uri in ena minuta"),
        ("ob 10:03 uri", "ob deseti uri in tri minute"),
        ("ob 10:21 uri", "ob deseti uri in enaindvajset minut"),
        ("Okoli 6.30 ure so odprli.", "Okoli šeste ure in trideset minut so odprli."),
        (
            "Glasovanje je predvideno za 23.35 uro.",
            "Glasovanje je predvideno za triindvajseto uro in petintrideset minut.",
        ),
        // Unchanged
        ("ob 17:00", "ob sedemnajstih"),
        ("ob 5h", "ob petih"),
        ("ob 10. uri", "ob deseti uri"),
        ("ob 5 urah", "ob petih urah"),
        ("v 1 uri", "v eni uri"),
        ("za 3 ure", "za tri ure"),
        ("2 uri", "dve uri"),
        ("007", "nič nič sedem"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
    let brk = brk();
    assert_eq!(numbers(Slovenian, "ob 8.30"), format!("ob osmih{brk}trideset"));
    assert_eq!(numbers(Slovenian, "od 8.30 do 16.00"), format!("od osmih{brk}trideset do šestnajstih"));
    assert_eq!(numbers(Slovenian, "Ura je 8.30"), format!("Ura je osem{brk}trideset"));
    assert_eq!(numbers(Slovenian, "05.03."), format!("petega{brk}tretjega."));
    assert_eq!(numbers(Slovenian, "08:30–16:00"), format!("osem{brk}trideset do šestnajst{brk}nič nič"));
}

/// The Slovenian listener's answers of 2026-11-24 to the questions of the
/// report above: without ura, ob 8:30 is ob osmih trideset (the Jezikovna
/// svetovalnica, 2016: ob 8.30 "manj formalno pa 'ob osmih trideset'"), do
/// 17:00 do sedemnajste and pred 10:00 pred deseto, the feminine ordinal of
/// the left-out ura after the other prepositions (SSKJ² úra "vstajati pred
/// šesto (uro); med tretjo in četrto (uro)"; SP 2001 deséta "poklicati po
/// ~i", ôsma "priti pred ~o", dvájseta "čakati do ~e"; Dobrovoljc 2017 and
/// 2021), one o'clock the feminine ena (Dobrovoljc 2017 "med dvanajsto in
/// (pol) eno"; SSKJ² úra "od polnoči do ene"), and the cardinal after okoli
/// and okrog (SP 2001 okóli "priti ~ desetih"; SSKJ² okrog "pride okrog
/// enajstih, enajste (ure)").
#[test]
fn slovenian_listeners_answers_of_2026_11_24_hours_without_ura() {
    let brk = brk();
    for (text, expected) in [
        // The listener's answers
        ("ob 8:30", format!("ob osmih{brk}trideset")),
        ("do 17:00", "do sedemnajste".to_owned()),
        ("pred 10:00", "pred deseto".to_owned()),
        ("Sestanek bo ob 8:30.", format!("Sestanek bo ob osmih{brk}trideset.")),
        ("Pridi do 17:00, prosim.", "Pridi do sedemnajste, prosim.".to_owned()),
        // ob and minutes, however the time is written
        ("ob 8.30", format!("ob osmih{brk}trideset")),
        ("ob 08:30", format!("ob osmih{brk}trideset")),
        ("Ob 20.15 se začne.", format!("Ob dvajsetih{brk}petnajst se začne.")),
        ("ob 1:30", format!("ob enih{brk}trideset")),
        ("ob 12:02", "ob dvanajstih in dve minuti".to_owned()),
        ("ob 8:05", "ob osmih in pet minut".to_owned()),
        ("ob 8:30 ali 9:30", format!("ob osmih{brk}trideset ali devetih{brk}trideset")),
        // The other prepositions with a whole hour
        ("od 8:00", "od osme".to_owned()),
        ("pred 10.00", "pred deseto".to_owned()),
        ("do 13.00", "do trinajste".to_owned()),
        ("po 10:00", "po deseti".to_owned()),
        ("po 2:00", "po drugi".to_owned()),
        ("do 24:00", "do štiriindvajsete".to_owned()),
        ("okoli 10:00", "okoli desetih".to_owned()),
        ("okrog 11.00", "okrog enajstih".to_owned()),
        // One o'clock
        ("do 1:00", "do ene".to_owned()),
        ("po 1:00", "po eni".to_owned()),
        ("pred 1:00", "pred eno".to_owned()),
        ("med 12:00 in 1:00", "med dvanajsto in eno".to_owned()),
        // Two whole hours (after od in -ih since the listener's second
        // answers, question 4)
        ("od 8:00 do 16:00", "od osmih do šestnajstih".to_owned()),
        ("od 8.00 do 16.00", "od osmih do šestnajstih".to_owned()),
        ("od 8:00–16:00", "od osmih do šestnajstih".to_owned()),
        ("med 8:00 in 10:00", "med osmo in deseto".to_owned()),
        ("ob 10:00 in 11:00", "ob desetih in enajstih".to_owned()),
        ("do 17:00 in 3 ure", "do sedemnajste in tri ure".to_owned()),
        // Unchanged: with ura, a range without a preposition, other prepositions
        ("ob 10:30 uri", "ob deseti uri in trideset minut".to_owned()),
        ("ob 11:00", "ob enajstih".to_owned()),
        ("do 17:00 ure", "do sedemnajste ure".to_owned()),
        ("od 8:00 do 16:00 ure", "od osme do šestnajste ure".to_owned()),
        ("8:00 do 16:00", format!("osem{brk}nič nič do šestnajst{brk}nič nič")),
        ("8:00–16:00", format!("osem{brk}nič nič do šestnajst{brk}nič nič")),
        ("za 10:00", format!("za deset{brk}nič nič")),
        ("proti 10:00", format!("proti deset{brk}nič nič")),
        ("ob 8:30:15", format!("ob osem{brk}trideset{brk}petnajst")),
        ("ob 0:30", format!("ob nič{brk}trideset")),
        ("do 5.11.", format!("do petega{brk}enajstega.")),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
    // Croatian keeps its own clock
    assert_eq!(numbers(Croatian, "do 17:00"), format!("do sedamnaest{brk}nula nula"));
}

/// The Slovenian listener's answers to the seven questions of 2026-11-24's
/// second round (questions 1, 2, 3, 5 and 7 confirmed the readings): two
/// whole hours after od are in -ih, od 8:00 do 16:00 od osmih do šestnajstih
/// (question 4; SSKJ² ósem "dela od osmih do štirih"), and minutes under ten
/// after do are read as the clock reads them, do 17:05 do sedemnajste nič pet
/// (question 6). Only do changes, the maintainer's decision: od, pred, po and
/// med keep "in pet minut", and so does ob (the first round). ob 8:00 do 9:00
/// stays ob osmih do devete, a question for the listener's next round.
#[test]
fn slovenian_listeners_second_answers_of_2026_11_24_od_osmih_and_nic_pet() {
    let brk = brk();
    for (text, expected) in [
        // The questions the listener confirmed
        ("od 8:30", format!("od osme{brk}trideset")),
        ("pred 10:30", format!("pred deseto{brk}trideset")),
        ("po 10:15", format!("po deseti{brk}petnajst")),
        ("od 8:00 do 16:30", format!("od osmih do šestnajstih{brk}trideset")),
        ("med 8:30 in 10:00", format!("med osmo{brk}trideset in deseto")),
        ("okoli 10:30", format!("okoli desetih{brk}trideset")),
        ("ob 8:30–9:00", format!("ob osmih{brk}trideset do devetih")),
        // Question 4: two whole hours after od
        ("od 8:00 do 16:00", "od osmih do šestnajstih".to_owned()),
        ("od 8:00–16:00", "od osmih do šestnajstih".to_owned()),
        ("Delam od 8.00 do 16.00.", "Delam od osmih do šestnajstih.".to_owned()),
        ("od 1:00 do 2:00", "od enih do dveh".to_owned()),
        // Question 6: minutes under ten after do
        ("do 17:05", format!("do sedemnajste{brk}nič pet")),
        ("do 17:02", format!("do sedemnajste{brk}nič dve")),
        ("do 9:09", format!("do devete{brk}nič devet")),
        ("do 1:05", format!("do ene{brk}nič pet")),
        ("Pridi do 17.05, prosim.", format!("Pridi do sedemnajste{brk}nič pet, prosim.")),
        // Unchanged
        ("do 17:00", "do sedemnajste".to_owned()),
        ("do 17:30", format!("do sedemnajste{brk}trideset")),
        ("od 8:00", "od osme".to_owned()),
        ("med 8:00 in 10:00", "med osmo in deseto".to_owned()),
        ("ob 8:00 do 9:00", "ob osmih do devete".to_owned()),
        ("ob 8:05", "ob osmih in pet minut".to_owned()),
        ("ob 12:02", "ob dvanajstih in dve minuti".to_owned()),
        ("od 8:05", "od osme in pet minut".to_owned()),
        ("pred 10:05", "pred deseto in pet minut".to_owned()),
        ("po 10:05", "po deseti in pet minut".to_owned()),
        ("med 8:05 in 10:00", "med osmo in pet minut in deseto".to_owned()),
        ("od 8:05 do 16:00", "od osmih in pet minut do šestnajstih".to_owned()),
        ("od 8:00 do 16:00 ure", "od osme do šestnajste ure".to_owned()),
        ("do 17:00 ure", "do sedemnajste ure".to_owned()),
        ("do 5.11.", format!("do petega{brk}enajstega.")),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
    // Croatian keeps its own clock
    assert_eq!(numbers(Croatian, "do 17:05"), format!("do sedamnaest{brk}nula pet"));
    assert_eq!(numbers(Croatian, "od 8:00 do 16:00"), format!("od osam{brk}nula nula do šesnaest{brk}nula nula"));
}

/// The Slovenian listener's answers of 2026-11-24, second round, on a time
/// with minutes and no ura: do 17:30 is do sedemnajste trideset, od 8:30 do
/// 16:00 "točno je od osmih trideset do šestnajstih", ob 8:05 ob osmih in pet
/// minut (the Jezikovna svetovalnica, "Zapis nepolne oz. necele ure", 2016:
/// "ob osmih in trideset minut"), okoli 10:00 okoli desetih stays. The cases
/// the listener was not asked about follow the same patterns: the feminine
/// ordinal and the minutes after do, od, pred, med, po; both hours in -ih in
/// a range with minutes after od or ob; minutes under ten with in and minut.
#[test]
fn slovenian_listeners_answers_of_2026_11_24_hours_with_minutes_without_ura() {
    let brk = brk();
    for (text, expected) in [
        // The listener's answers
        ("do 17:30", format!("do sedemnajste{brk}trideset")),
        ("od 8:30 do 16:00", format!("od osmih{brk}trideset do šestnajstih")),
        ("okoli 10:00", "okoli desetih".to_owned()),
        ("ob 8:05", "ob osmih in pet minut".to_owned()),
        ("Odprto od 8:30 do 16:00.", format!("Odprto od osmih{brk}trideset do šestnajstih.")),
        ("Pridi do 17:30, prosim.", format!("Pridi do sedemnajste{brk}trideset, prosim.")),
        // Minutes under ten
        ("ob 8:01", "ob osmih in ena minuta".to_owned()),
        ("ob 12:02", "ob dvanajstih in dve minuti".to_owned()),
        ("ob 08:03", "ob osmih in tri minute".to_owned()),
        ("ob 8.09", "ob osmih in devet minut".to_owned()),
        ("ob 8:10", format!("ob osmih{brk}deset")),
        ("do 17:05", format!("do sedemnajste{brk}nič pet")),
        // The ordinal and the minutes after the other prepositions
        ("do 17.30", format!("do sedemnajste{brk}trideset")),
        ("od 8:30", format!("od osme{brk}trideset")),
        ("pred 10:30", format!("pred deseto{brk}trideset")),
        ("po 10:15", format!("po deseti{brk}petnajst")),
        ("do 1:30", format!("do ene{brk}trideset")),
        ("med 8:30 in 10:00", format!("med osmo{brk}trideset in deseto")),
        ("med 8:00 in 10:30", format!("med osmo in deseto{brk}trideset")),
        ("okoli 10:30", format!("okoli desetih{brk}trideset")),
        ("okrog 11.45", format!("okrog enajstih{brk}petinštirideset")),
        // A range with minutes on either side
        ("od 8:00 do 16:30", format!("od osmih do šestnajstih{brk}trideset")),
        ("od 8.30 do 16.00", format!("od osmih{brk}trideset do šestnajstih")),
        ("od 8:30–16:00", format!("od osmih{brk}trideset do šestnajstih")),
        ("od 8:30 do 16:45", format!("od osmih{brk}trideset do šestnajstih{brk}petinštirideset")),
        ("od 8:05 do 16:00", "od osmih in pet minut do šestnajstih".to_owned()),
        ("ob 8:30–9:00", format!("ob osmih{brk}trideset do devetih")),
        // Unchanged: ura, no preposition, a date
        ("od 8:00 do 16:00", "od osmih do šestnajstih".to_owned()),
        ("ob 8:30", format!("ob osmih{brk}trideset")),
        ("ob 10:30 uri", "ob deseti uri in trideset minut".to_owned()),
        ("do 17:30 ure", "do sedemnajste ure in trideset minut".to_owned()),
        ("8:30 do 16:00", format!("osem{brk}trideset do šestnajst{brk}nič nič")),
        ("8:30–16:00", format!("osem{brk}trideset do šestnajst{brk}nič nič")),
        ("za 10:30", format!("za deset{brk}trideset")),
        ("do 5.11.", format!("do petega{brk}enajstega.")),
        ("od 1.12. do 5.12.", format!("od prvega{brk}dvanajstega do petega{brk}dvanajstega.")),
        ("do 17:30:15", format!("do sedemnajst{brk}trideset{brk}petnajst")),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
    // Croatian keeps its own clock
    assert_eq!(numbers(Croatian, "do 17:30"), format!("do sedamnaest{brk}trideset"));
}

/// The maintainer's report of 2026-11-25: MP3, MP4, MPEG4, MP1, MP2, ID3
/// and the like are never read as ordinals, in any language. MPEG-4. and
/// MP 3. before a small letter were the ordinal (MPEG četvrta datoteka, MP
/// treća datoteka), 1.mp3 lost its period, and MP3 128 kbps joined the 3
/// and the 128 into one number. Ordinals elsewhere stay ordinals.
#[test]
fn the_number_of_a_format_name_is_never_an_ordinal() {
    let item = item();
    for (language, cases) in [
        (
            Croatian,
            [
                ("MPEG-4. datoteka", "MPEG-četiri. datoteka".to_owned()),
                ("MP 3. datoteka", "MP tri. datoteka".to_owned()),
                ("ID 3. oznaka", "ID tri. oznaka".to_owned()),
                ("1.mp3", "jedan.mp tri".to_owned()),
                ("MP3 128 kbps", format!("MP{CODE} tri{item}sto dvadeset osam kbps")),
                ("U 3. razredu", "U trećem razredu".to_owned()),
                ("7.listopada", "sedmog  listopada".to_owned()),
                ("1 000 000", "milijun".to_owned()),
            ],
        ),
        (
            Serbian,
            [
                ("MPEG-4. datoteka", "MPEG-četiri. datoteka".to_owned()),
                ("MP 3. datoteka", "MP tri. datoteka".to_owned()),
                ("ID 3. oznaka", "ID tri. oznaka".to_owned()),
                ("1.mp3", "jedan.mp tri".to_owned()),
                ("MP3 128 kbps", format!("MP{CODE} tri{item}sto dvadeset osam kbps")),
                ("U 3. razredu", "U trećem razredu".to_owned()),
                ("7.oktobra", "sedmog  oktobra".to_owned()),
                ("1 000 000", "milion".to_owned()),
            ],
        ),
        (
            Bosnian,
            [
                ("MPEG-4. datoteka", "MPEG-četiri. datoteka".to_owned()),
                ("MP 3. datoteka", "MP tri. datoteka".to_owned()),
                ("ID 3. oznaka", "ID tri. oznaka".to_owned()),
                ("1.mp3", "jedan.mp tri".to_owned()),
                ("MP3 128 kbps", format!("MP{CODE} tri{item}sto dvadeset osam kbps")),
                ("U 3. razredu", "U trećem razredu".to_owned()),
                ("7.oktobra", "sedmog  oktobra".to_owned()),
                ("1 000 000", "milion".to_owned()),
            ],
        ),
        (
            Slovenian,
            [
                ("MPEG-4. datoteka", "MPEG-štiri. datoteka".to_owned()),
                ("MP 3. datoteka", "MP tri. datoteka".to_owned()),
                ("ID 3. oznaka", "ID tri. oznaka".to_owned()),
                ("1.mp3", "ena.mp tri".to_owned()),
                ("MP3 128 kbps", format!("MP{CODE} tri{item}sto osemindvajset kbps")),
                ("v 3. razredu", "v tretjem razredu".to_owned()),
                ("7. oktobra", "sedmega oktobra".to_owned()),
                ("1 000 000", "milijon".to_owned()),
            ],
        ),
    ] {
        for (text, expected) in cases {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
}

/// The scale words of each language, and the form a group that ends in one
/// asks of them: the singular above the thousand in Croatian, Serbian and
/// Bosnian (dvadeset jedan milijun), the genitive plural of a compound in
/// Slovenian (enaindvajset milijonov) and of every number that ends in one
/// in Polish (dwadzieścia jeden milionów)
#[test]
fn the_scale_words_of_each_language() {
    for (language, rows) in [
        (
            Language::Croatian,
            &[
                ("1000", "tisuću"),
                ("21000", "dvadeset jedna tisuća"),
                ("21000000", "dvadeset jedan milijun"),
                ("1000000000000", "bilijun"),
                ("1000000000000000000000000", "kvadrilijun"),
            ][..],
        ),
        (
            Language::Serbian,
            &[("1000", "hiljadu"), ("21000", "dvadeset jedna hiljada"), ("21000000", "dvadeset jedan milion")][..],
        ),
        (
            Language::Bosnian,
            &[("1000", "hiljadu"), ("21000", "dvadeset jedna hiljada"), ("21000000", "dvadeset jedan milion")][..],
        ),
        (
            Language::Slovenian,
            &[
                ("1000", "tisoč"),
                ("21000", "enaindvajset tisoč"),
                ("21000000", "enaindvajset milijonov"),
                ("1000000000000", "bilijon"),
            ][..],
        ),
        (
            Language::Polish,
            &[
                ("1000", "tysiąc"),
                ("21000", "dwadzieścia jeden tysięcy"),
                ("21000000", "dwadzieścia jeden milionów"),
                ("1000000000000", "bilion"),
                ("1000000000000000000000000", "kwadrylion"),
            ][..],
        ),
    ] {
        let reader = NumberReader::new(language);
        for &(number, words) in rows {
            assert_eq!(reader.number_to_words(number), words, "{language:?} {number}");
        }
    }
}

/// The review of 2026-12-25 (ISSUES.md I-124): stoljeće, poduzeće and the like
/// are neuter, and took the feminine numeral. The feminine genitives that end
/// alike stay feminine.
#[test]
fn neuter_nouns_in_e_take_the_neuter_numeral() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("21. stoljeće je počelo", "dvadeset prvo stoljeće je počelo"),
            ("20. stoleće", "dvadeseto stoleće"),
            ("1. desetljeće", "prvo desetljeće"),
            ("1 poduzeće", "jedno poduzeće"),
            ("1. preduzeće", "prvo preduzeće"),
            ("1. piće", "prvo piće"),
            ("1. vijeće", "prvo vijeće"),
            ("1 raskršće", "jedno raskršće"),
            ("2. poluvrijeme", "drugo poluvrijeme"),
            ("2. poluvreme", "drugo poluvreme"),
            ("1 prezime", "jedno prezime"),
            ("1 prase", "jedno prase"),
            ("3. dostignuće", "treće dostignuće"),
            ("1. svijeće", "prve svijeće"),
            ("1 leće", "jedne leće"),
            ("1. zime", "prve zime"),
            ("1. kuće", "prve kuće"),
            ("1 gošće", "jedne gošće"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
}

/// The review of 2026-12-25 (ISSUES.md I-125): the left number of a range took
/// the gender the noun's form after the right number seemed to show, "jedna do
/// dva dana", "jedne do dvije godine", Slovenian "ena do dva meseca".
#[test]
fn a_range_that_begins_with_one_has_the_nouns_gender() {
    for (language, two) in [(Croatian, "dvije"), (Serbian, "dve"), (Bosnian, "dvije")] {
        for (text, expected) in [
            ("1-2 dana", "jedan do dva dana".to_owned()),
            ("1–2 sata", "jedan do dva sata".to_owned()),
            ("1-3 mjeseca", "jedan do tri mjeseca".to_owned()),
            ("21-22 dana", "dvadeset jedan do dvadeset dva dana".to_owned()),
            ("1-5 dana", "jedan do pet dana".to_owned()),
            ("1-5 stolova", "jedan do pet stolova".to_owned()),
            ("1-5 sati", "jedan do pet sati".to_owned()),
            ("1-2 mjesta", "jedno do dva mjesta".to_owned()),
            ("1-2 pitanja", "jedno do dva pitanja".to_owned()),
            ("1-2 konja", "jedan do dva konja".to_owned()),
            ("1-2 godine", format!("jedna do {two} godine")),
            ("1-2 stvari", format!("jedna do {two} stvari")),
            ("1-5 godina", "jedna do pet godina".to_owned()),
            ("2-5 godina", format!("{two} do pet godina")),
            ("2-5 dana", "dva do pet dana".to_owned()),
            ("za 1-2 dana", "za jedan do dva dana".to_owned()),
            ("za 1-2 godine", format!("za jednu do {two} godine")),
            ("od 1-2 dana", "od jednog do dva dana".to_owned()),
            ("1 do 2 dana", "jedan do dva dana".to_owned()),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
    for (text, expected) in [
        ("1–3 leta", "eno do tri leta"),
        ("1–2 leti", "eno do dve leti"),
        ("1–5 let", "eno do pet let"),
        ("2–5 let", "dve do pet let"),
        ("1-3 mesta", "eno do tri mesta"),
        ("1-2 meseca", "en do dva meseca"),
        ("1–3 mesece", "en do tri mesece"),
        ("1-3 otroci", "en do trije otroci"),
        ("1–2 dni", "en do dva dni"),
        ("1-3 ure", "ena do tri ure"),
        ("1–5 ur", "ena do pet ur"),
        ("1-2 strani", "ena do dve strani"),
        ("za 1–2 uri", "za eno do dve uri"),
        ("od 1 do 2 let", "od enega do dveh let"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-126): a range of ordinals typed with
/// blanks around a hyphen was cut into two sentences at the first period. A
/// dash behind which nothing is counted, or a smaller number stands, is still
/// one between two sentences.
#[test]
fn ordinals_with_a_spaced_hyphen_are_a_range() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("10. - 15. svibnja", "desetog do petnaestog svibnja"),
            ("10.- 15. svibnja", "desetog do petnaestog svibnja"),
            ("10. – 15. svibnja", "desetog do petnaestog svibnja"),
            ("od 1. - 4. razreda", "od prvog do četvrtog razreda"),
            ("1. - 4. razred", "prvi do četvrti razred"),
            ("Cilj 3. - 5. je novi", "Cilj tri. - pet je novi"),
            ("Imam 2. - 3 dana", "Imam dva. - tri dana"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
    for (text, expected) in [
        ("10. - 15. maja", "desetega do petnajstega maja"),
        ("10. – 15. maja", "desetega do petnajstega maja"),
        ("10.-15. maja", "desetega do petnajstega maja"),
        ("od 1. - 4. razreda", "od prvega do četrtega razreda"),
        ("1. – 4. razred", "prvi do četrti razred"),
        ("10. – 15. je", "deset. – petnajst je"),
        ("15. - 10. maja", "petnajst. - desetega maja"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-127): the lower number of a fraction
/// counts nothing. In Slovenian it is the name of the number, dve, as in 1/2
/// alone (the listener's second report of November 2026).
#[test]
fn the_lower_number_of_a_fraction_does_not_agree() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("1/2 žličice soli", "jedan/dva žličice soli"),
            ("1/2 litre", "jedan/dva litre"),
            ("3/2 godine", "tri/dva godine"),
            ("1/2 min", "jedan/dva min"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
    assert_eq!(numbers(Croatian, "2 žličice"), "dvije žličice");
    for (text, expected) in [("1/2", "ena/dve"), ("1/2 ure", "ena/dve ure"), ("1/2 meseca", "ena/dve meseca")] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-131): the first letter of a word in č,
/// š or ž was the end of the phrase, and the number the hour.
#[test]
fn slovenian_ob_1_before_a_word_in_s_with_a_caron_is_not_the_hour() {
    for (text, expected) in [
        ("ob 1 šoli", "ob eni šoli"),
        ("ob 1 članu ekipe", "ob enem članu ekipe"),
        ("ob 1 žlici", "ob eni žlici"),
        ("ob 1 hiši", "ob eni hiši"),
        ("ob 1", "ob enih"),
        ("ob 1…", "ob enih…"),
        ("„ob 1“", "„ob enih“"),
        ("ob 1 – zjutraj", "ob enih – zjutraj"),
        ("ob 1 zjutraj", "ob enih zjutraj"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-135): a zero before a period and
/// three digits begins no thousands, so the period is the decimal point. A dose
/// of 0.005 mg was read as 5 mg.
#[test]
fn a_zero_before_a_period_begins_a_decimal() {
    for language in [Croatian, Serbian, Bosnian] {
        let point = "\u{2024}";
        let unit = if language == Croatian { "stupnja Celzija" } else { "stepena Celzijusa" };
        let euro = if language == Croatian || language == Bosnian { "eura" } else { "evra" };
        for (text, expected) in [
            ("0.005 mg", format!("nula{point}nula nula pet mg")),
            ("0.500 kg", format!("nula{point}petsto kg")),
            ("0.125", format!("nula{point}sto dvadeset pet")),
            ("0.500 °C", format!("nula{point}petsto {unit}")),
            ("2.5 °C", format!("dva{point}pet {unit}")),
            ("0.005 %", format!("nula{point}nula nula pet posto")),
            ("0.500 €", format!("nula zarez pet nula nula {euro}")),
            ("$0.500", "nula zarez pet nula nula dolara".to_owned()),
            ("$0,500", "nula zarez pet nula nula dolara".to_owned()),
            ("0 500", "nula petsto".to_owned()),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
    assert_eq!(numbers(Croatian, "1.500 kg"), "tisuću petsto kg");
    assert_eq!(numbers(Croatian, "10.500 €"), "deset tisuća petsto eura");
    for (text, expected) in [
        ("0.005 mg", "nič\u{2024}nič nič pet mg"),
        ("0.005 %", "nič\u{2024}nič nič pet odstotka"),
        ("2.5 °C", "dve\u{2024}pet stopinje Celzija"),
        ("0.500 €", "nič celih petsto evra"),
        ("1.500 °C", "tisoč petsto stopinj Celzija"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-137): any character that is not ASCII
/// was a letter to the thousands, so before a dash, a degree sign or an arrow,
/// and before a unit written on, 10.000 was *deset točka nula nula nula*. And
/// a range of such numbers says *do*, as every other one.
#[test]
fn thousands_before_a_dash_a_unit_or_a_sign() {
    for (language, thousand, thousands, two) in [
        (Croatian, "tisuću", "tisuća", "dvije tisuće"),
        (Serbian, "hiljadu", "hiljada", "dve hiljade"),
        (Bosnian, "hiljadu", "hiljada", "dvije hiljade"),
    ] {
        let degrees = if language == Croatian { "stupnjeva Celzija" } else { "stepeni Celzijusa" };
        for (text, expected) in [
            ("10.000–15.000 kuna", format!("deset {thousands} do petnaest {thousands} kuna")),
            ("10 000–15 000 kuna", format!("deset {thousands} do petnaest {thousands} kuna")),
            ("10 000 – 15 000 kuna", format!("deset {thousands} – petnaest {thousands} kuna")),
            ("1.000-2.000 ljudi", format!("{thousand} do {two} ljudi")),
            ("500–1.000 kuna", format!("petsto do {thousand} kuna")),
            ("500-1.000 kuna", format!("petsto do {thousand} kuna")),
            ("500–1 000 kuna", format!("petsto do {thousand} kuna")),
            ("1–1.000 kuna", format!("jedna do {thousand} kuna")),
            ("1.500kg", format!("{thousand} petsto kg")),
            ("1 500kg", format!("{thousand} petsto kg")),
            ("1.000ljudi", format!("{thousand} ljudi")),
            ("1.000°C", format!("{thousand} {degrees}")),
            ("1.000→2.000", format!("{thousand} → {two}")),
            ("1.000x brže", format!("{thousand} puta brže")),
        ] {
            assert_eq!(numbers(language, text).replace("  ", " "), expected, "{language:?} {text}");
        }
        // Still identifiers: a letter after groups set off by blanks, digits
        // after the letters, a smaller number after the hyphen
        let thousands_in = |text: &str| numbers(language, text).contains(&thousand[..4]);
        for text in ["12 345a", "1.234b5", "telefon 123 456"] {
            assert!(!thousands_in(text), "{language:?} {text}: {}", numbers(language, text));
        }
        assert!(!numbers(language, "2.000-1.000").contains(" do "), "{language:?}");
    }
    for (text, expected) in [
        ("10.000–15.000 ljudi", "deset tisoč do petnajst tisoč ljudi"),
        ("10 000–15 000 ljudi", "deset tisoč do petnajst tisoč ljudi"),
        ("1.000-2.000 ljudi", "tisoč do dva tisoč ljudi"),
        ("500–1.000 evrov", "petsto do tisoč evrov"),
        ("500–1 000 evrov", "petsto do tisoč evrov"),
        ("1 500kg", "tisoč petsto kg"),
        ("1.000x", "tisočkrat"),
    ] {
        assert_eq!(numbers(Slovenian, text).replace("  ", " "), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-138): the period after the second
/// number of a range is the first one's too. It ended the sentence: *pet do
/// sedam. listopada*.
#[test]
fn a_range_of_ordinals_with_one_period() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("5-7. listopada", "petog do sedmog listopada"),
            ("5–7. listopada", "petog do sedmog listopada"),
            ("1–4. razred", "prvi do četvrti razred"),
            ("3-4. mjesto", "treće do četvrto mjesto"),
            ("u 5-8. razredu", "u petom do osmom razredu"),
            // Nothing counted: the period ends the sentence
            ("Ima ih 5-7. Sutra dolaze.", "Ima ih pet do sedam. Sutra dolaze."),
            ("Ima ih 5-7. i idu dalje", "Ima ih pet do sedam. i idu dalje"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
        let years = numbers(language, "1991-1995. godine");
        assert!(years.contains(" prve do ") && years.ends_with(" pete godine"), "{language:?} {years}");
        // The same words as with both periods
        for (one, both) in [("5–7. 10. 2026.", "5.–7. 10. 2026."), ("5-7.10.2026.", "5.-7.10.2026.")] {
            assert_eq!(numbers(language, one), numbers(language, both), "{language:?} {one}");
        }
    }
}

/// The review of 2026-12-25 (ISSUES.md I-139): what the second number of a
/// range is written on to was lost or read as the letter: *dva do tri iks*, and
/// *2–3× dnevno* without the *puta*.
#[test]
fn a_range_of_times_and_of_compounds() {
    for language in [Croatian, Serbian, Bosnian] {
        for (text, expected) in [
            ("2-3x dnevno", "dva do tri puta dnevno"),
            ("2–3× dnevno", "dva do tri puta dnevno"),
            ("1-2x tjedno", "jedan do dva puta tjedno"),
            ("2-3-puta", "dva do tri puta"),
            ("2-3-dnevni izlet", "dvodnevni do trodnevni izlet"),
            ("2x–3x dnevno", "dva puta–tri puta dnevno"),
            ("1920x1080", "tisuću devetsto dvadeset puta tisuću osamdeset"),
        ] {
            let expected = if language == Croatian { expected.into() } else { expected.replace("tisuću", "hiljadu") };
            assert_eq!(numbers(language, text).replace(" – ", "–"), expected, "{language:?} {text}");
        }
        assert!(numbers(language, "2 xerox").ends_with(" xerox"), "{language:?}");
    }
    for (text, expected) in [
        ("2-3x dnevno", "dvakrat do trikrat dnevno"),
        ("2–3× dnevno", "dvakrat do trikrat dnevno"),
        ("2-3-krat", "dvakrat do trikrat"),
        ("1-2x", "enkrat do dvakrat"),
        ("2-3-letni otroci", "dvoletni do triletni otroci"),
    ] {
        assert_eq!(numbers(Slovenian, text), expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-140): every genitive plural in -a that
/// was in no list was a feminine noun, and one in -iju made *jednu*.
#[test]
fn a_range_from_one_to_five_or_more_has_the_nouns_gender() {
    for (language, two) in [(Croatian, "dvije"), (Serbian, "dve"), (Bosnian, "dvije")] {
        let minutes = if language == Serbian { "jednog" } else { "jedne" };
        for (text, expected) in [
            ("1-5 gostiju", "jedan do pet gostiju".to_owned()),
            ("1-6 igrača", "jedan do šest igrača".to_owned()),
            ("1-10 radnika", "jedan do deset radnika".to_owned()),
            ("1-5 gradova", "jedan do pet gradova".to_owned()),
            ("1-10 pitanja", "jedno do deset pitanja".to_owned()),
            ("1-5 mjesta", "jedno do pet mjesta".to_owned()),
            ("1-5 kuća", "jedna do pet kuća".to_owned()),
            ("1-5 stranica", "jedna do pet stranica".to_owned()),
            ("1-5 osoba", "jedna do pet osoba".to_owned()),
            ("1-5 sekundi", "jedna do pet sekundi".to_owned()),
            ("1-5 torbi", "jedna do pet torbi".to_owned()),
            ("1-5 mjeseci", "jedan do pet mjeseci".to_owned()),
            ("1-5 trgovina", "jedna do pet trgovina".to_owned()),
            ("2-5 sekundi", format!("{two} do pet sekundi")),
            ("2-5 žlica", format!("{two} do pet žlica")),
            ("2-5 gostiju", "dva do pet gostiju".to_owned()),
            ("nakon 1-5 minuta", format!("nakon {minutes} do pet minuta")),
            ("nakon otprilike 1-5 sekundi", "nakon otprilike jedne do pet sekundi".to_owned()),
            ("za 1-5 sekundi", "za jednu do pet sekundi".to_owned()),
            ("za 1-5 gostiju", "za jednog do pet gostiju".to_owned()),
            ("od 1-5 godina", "od jedne do pet godina".to_owned()),
            ("s 1-5 prijatelja", "s jednim do pet prijatelja".to_owned()),
            ("s 1-5 godina", "s jednom do pet godina".to_owned()),
            ("1-2 prijatelja", "jedan do dva prijatelja".to_owned()),
            ("1-2 pravila", "jedno do dva pravila".to_owned()),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
}

/// Every language that has the grammar of Croatian, with its own number words.
const SOUTHERN: [Language; 3] = [Croatian, Serbian, Bosnian];

/// A Croatian reading in the number words of `language`.
fn in_language(language: Language, croatian: &str) -> String {
    let mut text = croatian.to_owned();
    if language != Croatian {
        for (from, to) in [
            ("tisućit", "hiljadit"),
            ("tisuću", "hiljadu"),
            ("tisuće", "hiljade"),
            ("tisuća", "hiljada"),
            ("milijuna", "miliona"),
            ("milijun", "milion"),
        ] {
            text = text.replace(from, to);
        }
    }
    if language == Serbian {
        for (from, to) in [("dvije", "dve"), ("dvjesto", "dvesta"), (" eura", " evra")] {
            text = text.replace(from, to);
        }
    }
    text
}

fn assert_southern(cases: &[(&str, &str)]) {
    for language in SOUTHERN {
        for (text, expected) in cases {
            // (the glued words are set off by a second space)
            let read = numbers(language, text).replace("  ", " ");
            assert_eq!(read, in_language(language, expected), "{language:?} {text}");
        }
    }
}

fn assert_slovenian(cases: &[(&str, &str)]) {
    for (text, expected) in cases {
        assert_eq!(numbers(Slovenian, text).replace("  ", " "), *expected, "{text}");
    }
}

/// The review of 2026-12-25 (ISSUES.md I-142): iOS 18.2. was the eighteenth of
/// February.
#[test]
fn versions_marks_and_sections_are_no_dates() {
    let b = &brk();
    assert_southern(&[
        ("Koristim iOS 18.2.", "Koristim iOS osamnaest\u{2024}dva."),
        ("Instalirao sam Windows 8.1.", "Instalirao sam Windows osam\u{2024}jedan."),
        ("u iOS-u 18.2. radi", "u iOS-u osamnaest\u{2024}dva radi"),
        ("verzija 10.5.12", "verzija deset\u{2024}pet\u{2024}dvanaest"),
        ("Ocjena je 4.5.", "Ocjena je četiri\u{2024}pet."),
        ("s prosjekom od 3.8.", "s prosjekom od tri\u{2024}osam."),
        ("slika 3.4. prikazuje", "slika tri\u{2024}četiri prikazuje"),
        ("vidjeti dio 4.4.", "vidjeti dio četiri\u{2024}četiri."),
        ("u dijelu 6.1. ili", "u dijelu šest\u{2024}jedan ili"),
        // Still dates
        ("Vidimo se 18.2.", &format!("Vidimo se osamnaestog{b}drugog.")),
        ("Rođen je 5.3. u Zagrebu", &format!("Rođen je petog{b}trećeg u Zagrebu")),
        ("Na primjer 5.3. radi", &format!("Na primjer petog{b}trećeg radi")),
        ("Slikanje 5.3. ujutro", &format!("Slikanje petog{b}trećeg ujutro")),
        ("verzija 18.2.2026. donosi", &format!("verzija osamnaestog{b}drugog{b}dvije tisuće dvadeset šeste donosi")),
    ]);
    assert_slovenian(&[
        ("Uporabljam iOS 18.2.", "Uporabljam iOS osemnajst\u{2024}dve."),
        ("Ocena je 4.5.", "Ocena je štiri\u{2024}pet."),
        ("slika 3.4. prikazuje", "slika tri\u{2024}štiri prikazuje"),
        ("Vidimo se 18.2.", &format!("Vidimo se osemnajstega{b}drugega.")),
        ("Dela 5.3. zvečer", &format!("Dela petega{b}tretjega zvečer")),
        ("Na primer 5.3. pride", &format!("Na primer petega{b}tretjega pride")),
    ]);
}

/// ISSUES.md I-143: 125.pdf was *sto dvadeset peti pdf*.
#[test]
fn the_number_of_a_file_is_no_ordinal() {
    assert_southern(&[
        ("Račun 125.pdf", "Račun sto dvadeset pet.pdf"),
        ("slika 1.jpg", "slika jedan.jpg"),
        ("2.exe", "dva.exe"),
        ("3.com", "tri.com"),
        ("7.listopada", "sedmog listopada"),
        ("na 2.katu", "na drugom katu"),
        ("u 3.a razredu", "u trećem a razredu"),
    ]);
    assert_slovenian(&[("Račun 125.pdf", "Račun sto petindvajset.pdf"), ("7.oktobra", "sedmega oktobra")]);
}

/// ISSUES.md I-144: the word behind a year gave it its ending, *1995. osnovan*
/// was *devedeset peti*.
#[test]
fn a_year_is_a_year_whatever_follows_it() {
    assert_southern(&[
        ("klub je 1995. osnovan", "klub je tisuću devetsto devedeset pete osnovan"),
        ("klub je 1995. postao prvak", "klub je tisuću devetsto devedeset pete postao prvak"),
        ("Od 2010. radi", "Od dvije tisuće desete radi"),
        ("u 1995. je", "u tisuću devetsto devedeset petoj je"),
        ("za 2012. planira", "za dvije tisuće dvanaestu planira"),
        ("u 2005. i 2006. bio", "u dvije tisuće petoj i dvije tisuće šestoj bio"),
        ("od 1995. do 2000. radi", "od tisuću devetsto devedeset pete do dvije tisućite radi"),
        ("sezona 1995. bila", "sezona tisuću devetsto devedeset peta bila"),
        ("2010. god.", "dvije tisuće desete god."),
        ("u usporedbi s 2010. pada", "u usporedbi s dvije tisuće desetom pada"),
        // As it was
        ("1995. godine", "tisuću devetsto devedeset pete godine"),
        ("u 1995. godini", "u tisuću devetsto devedeset petoj godini"),
        ("Bilo je 1995. Danas", "Bilo je tisuću devetsto devedeset pet. Danas"),
    ]);
    assert_eq!(numbers(Croatian, "1000. korisnik"), "tisućiti korisnik");
    assert_eq!(numbers(Croatian, "u članku 1244. stoji"), "u članku tisuću dvjesto četrdeset četvrtom stoji");
}

/// ISSUES.md I-145: *0,5-1 ml* was *nula zarez pet-jedan ml*, a word of its own
/// between the dash.
#[test]
fn a_range_with_a_decimal_says_do() {
    assert_southern(&[
        ("0,5-1 ml", "nula zarez pet do jedan ml"),
        ("1,5–2 sata", "jedan zarez pet do dva sata"),
        ("2-2,5 godine", "dvije do dva zarez pet godine"),
        ("1-1,5 godine", "jedna do jedan zarez pet godine"),
        ("0,5-1 žlice", "nula zarez pet do jedne žlice"),
        ("1,5-2 €", "jedan zarez pet do dva eura"),
        ("(0,53-0,71)", "(nula zarez pedeset tri do nula zarez sedamdeset jedan)"),
        ("1.5-2.5 kg", "jedan\u{2024}pet do dva\u{2024}pet kg"),
        ("od 15-20.3.", &format!("od petnaestog do dvadesetog{}trećeg.", brk())),
        // A dash with blanks is a pause, a smaller number behind it no range
        ("1,5 - 2 sata", "jedan zarez pet - dva sata"),
        ("2,5-1 sata", "dva zarez pet-jedan sata"),
    ]);
    assert!(numbers(Croatian, "36,5–37,5 °C").contains("zarez pet do trideset sedam zarez pet stupnja"));
    assert_slovenian(&[
        ("0,5-1 ml", "nič celih pet do en ml"),
        ("1,5–2 uri", "ena cela pet do dve uri"),
        ("1-1,5 leta", "eno do ena cela pet leta"),
        ("2-2,5 ure", "dve do dve celi pet ure"),
        ("do 0,5–1 %", "do nič celih pet do enega odstotka"),
        ("36,5–37,5 °C", "šestintrideset celih pet do sedemintrideset celih pet stopinje Celzija"),
    ]);
}

/// ISSUES.md I-146: *1. otvorite aplikaciju* was *prve otvorite*.
#[test]
fn the_number_of_a_step_is_no_ordinal() {
    assert_southern(&[
        ("1. otvorite aplikaciju", "jedan. otvorite aplikaciju"),
        ("2. kliknite na gumb", "dva. kliknite na gumb"),
        ("3. pokušajte ponovno", "tri. pokušajte ponovno"),
        ("1. otvori datoteku", "jedan. otvori datoteku"),
        ("4. instaliraj program", "četiri. instaliraj program"),
        // Nouns and adjectives in -ite, and the noun prijava
        ("1. zaštite", "prve zaštite"),
        ("u 1. prijavi", "u prvoj prijavi"),
    ]);
    assert_slovenian(&[
        ("1. odprite program", "ena. odprite program"),
        ("2. kliknite gumb", "dve. kliknite gumb"),
        ("3. klikni gumb", "tri. klikni gumb"),
        ("1. zaščite", "prve zaščite"),
    ]);
}

/// ISSUES.md I-147: the first number of *1., 2. i 3. razred* ended the sentence.
#[test]
fn ordinals_joined_by_commas_share_their_noun() {
    assert_southern(&[
        ("1., 2. i 3. razred", "prvi, drugi i treći razred"),
        ("učenici 1., 3. i 5. razreda", "učenici prvog, trećeg i petog razreda"),
        ("u 1., 2. i 3. razredu", "u prvom, drugom i trećem razredu"),
        ("1., 2., 5.-8. razred", "prvi, drugi, peti do osmi razred"),
        ("1., 8. i 15. dana", "prvog, osmog i petnaestog dana"),
        (
            "2025., 2026. i 2027. godine",
            "dvije tisuće dvadeset pete, dvije tisuće dvadeset šeste i dvije tisuće dvadeset sedme godine",
        ),
        // Nothing is counted: the periods stay
        ("1., 2. i 3. je", "jedan., dva i tri je"),
    ]);
    assert_eq!(numbers(Croatian, "u 0., 2. i 6. tjednu"), "u nultom, drugom i šestom tjednu");
    assert_slovenian(&[
        ("1., 2. in 3. razred", "prvi, drugi in tretji razred"),
        ("v 1., 2. in 3. razredu", "v prvem, drugem in tretjem razredu"),
    ]);
}

/// ISSUES.md I-148: a slash between two ordinals ended the sentence before it.
#[test]
fn ordinals_joined_by_a_slash_have_a_short_pause() {
    let b = &brk();
    assert_southern(&[
        (
            "školska godina 2023./2024. je počela",
            &format!("školska godina dvije tisuće dvadeset treća{b}dvije tisuće dvadeset četvrta je počela"),
        ),
        ("sezona 2005./06.", &format!("sezona dvije tisuće peta{b}šesta.")),
        ("neutropenija 3./4. stupnja", &format!("neutropenija trećeg{b}četvrtog stupnja")),
        ("u noći 31.12./1.1. bilo", &format!("u noći trideset prvog{b}dvanaestog{b}prvog{b}prvog bilo")),
    ]);
    assert_eq!(
        numbers(Croatian, "u noći 24./25. prosinca"),
        format!("u noći dvadeset četvrtog{b}dvadeset petog prosinca")
    );
    assert_slovenian(&[
        ("šolsko leto 2023./2024.", &format!("šolsko leto dva tisoč triindvajset{b}dva tisoč štiriindvajset.")),
        ("v noči 24./25. decembra", &format!("v noči štiriindvajsetega{b}petindvajsetega decembra")),
    ]);
}

/// ISSUES.md I-149: *igrač 1 pobjeđuje* was *igrač jedno*, *1. dio* *prvo dio*.
#[test]
fn a_number_before_a_verb_is_a_name_and_dio_is_masculine() {
    assert_southern(&[
        ("igrač 1 pobjeđuje", "igrač jedan pobjeđuje"),
        ("epizoda 2 počinje", "epizoda dva počinje"),
        ("opcija 2 omogućuje izlaz", "opcija dva omogućuje izlaz"),
        ("terminal 1 ostaje zatvoren", "terminal jedan ostaje zatvoren"),
        ("Voyager 1 prikazuje", "Voyager jedan prikazuje"),
        ("1. dio", "prvi dio"),
        ("3. dio filma", "treći dio filma"),
        ("1 dio", "jedan dio"),
        ("1 posao", "jedan posao"),
        ("1 misao", "jedna misao"),
        // Nouns that are spelled like verbs
        ("2 radiopostaje", "dvije radiopostaje"),
        ("u sezoni 2 pobjede", "u sezoni dvije pobjede"),
        ("2 oluje", "dvije oluje"),
        ("1 država", "jedna država"),
        ("2 lire", "dvije lire"),
    ]);
}

/// ISSUES.md I-150: 192.168.100.200 was *sto devedeset dvije milijarde*.
#[test]
fn an_ip_address_is_read_group_by_group() {
    assert_southern(&[
        ("192.168.100.200", "sto devedeset dva\u{2024}sto šezdeset osam\u{2024}sto\u{2024}dvjesto"),
        ("10.100.200.150", "deset\u{2024}sto\u{2024}dvjesto\u{2024}sto pedeset"),
        // Thousands
        ("1.200.000.000", "milijarda dvjesto milijuna"),
        ("132.457", "sto trideset dvije tisuće četiristo pedeset sedam"),
    ]);
    assert_slovenian(&[
        ("192.168.100.200", "sto dvaindevetdeset\u{2024}sto oseminšestdeset\u{2024}sto\u{2024}dvesto"),
        ("1.200.000.000", "milijarda dvesto milijonov"),
    ]);
}

/// ISSUES.md I-151: *krajem 19. i početkom 20. stoljeća* was *krajem devetnaest*.
#[test]
fn an_ordinal_shares_the_noun_behind_the_next_one() {
    for language in SOUTHERN {
        for (text, expected) in [
            ("krajem 19. i početkom 20. stoljeća", "krajem devetnaestog i početkom dvadesetog stoljeća"),
            ("krajem 19. i početkom 20. veka", "krajem devetnaestog i početkom dvadesetog veka"),
            ("od 5. do uključivo 7. razreda", "od petog do uključivo sedmog razreda"),
            ("u 4. i u 12. tjednu", "u četvrtom i u dvanaestom tjednu"),
            // Nothing says that they share it
            ("Ima ih 19. i oko 20. stoljeća", "Ima ih devetnaest i oko dvadesetog stoljeća"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
    assert_slovenian(&[
        ("konec 19. in začetek 20. stoletja", "konec devetnajstega in začetek dvajsetega stoletja"),
        ("v 19. in v začetku 20. stoletja", "v devetnajstem in v začetku dvajsetega stoletja"),
    ]);
}

/// ISSUES.md I-152: *3. b razreda* was *tri b razreda*.
#[test]
fn a_school_class_with_a_letter() {
    assert_southern(&[
        ("učenici 3. b razreda", "učenici trećeg b razreda"),
        ("u 3. a razredu", "u trećem a razredu"),
        ("4. C razred", "četvrti C razred"),
        ("i 3. a razredi", "i treći a razredi"),
        // The conjunction
        ("2007. a razredi", "dvije tisuće sedme a razredi"),
    ]);
    assert_slovenian(&[
        ("učenci 3. b razreda", "učenci tretjega b razreda"),
        ("v 3. a razredu", "v tretjem a razredu"),
        ("Bil je 1. v razredu", "Bil je ena v razredu"),
    ]);
}

/// ISSUES.md I-153: *€5–10* was *pet eura – deset*, which is heard as 5,10.
#[test]
fn a_range_of_prices_with_the_currency_before_it() {
    assert_southern(&[
        ("€5–10", "pet do deset eura"),
        ("$5-10", "pet do deset dolara"),
        ("€1,5–2", "jedan zarez pet do dva eura"),
        ("€1.000–2.000", "tisuću do dvije tisuće eura"),
        ("od €20 do €30", "od dvadeset eura do trideset eura"),
        ("€20-€30", "dvadeset eura-trideset eura"),
    ]);
    // The scale would be both numbers'
    assert_eq!(numbers(Croatian, "$5–10 milijuna"), "pet dolara – deset milijuna");
    assert_slovenian(&[
        ("€5–10", "pet do deset evrov"),
        ("do €5–10", "do petih do desetih evrov"),
        ("€1–2", "en do dva evra"),
    ]);
}

/// ISSUES.md I-154: *2. dana* was *druga dana*.
#[test]
fn an_ordinal_before_dana_at_the_head_of_a_phrase() {
    assert_southern(&[
        ("2. dana", "drugog dana"),
        ("3. dana liječenja", "trećeg dana liječenja"),
        ("i 3. stupnja", "i trećeg stupnja"),
        ("8. i 11. dana", "osmog i jedanaestog dana"),
        ("2. nagrada", "druga nagrada"),
        ("1. strana", "prva strana"),
    ]);
}

/// ISSUES.md I-155: *1700. godišnjica* was the year, *sedamstote godišnjica*.
#[test]
fn an_anniversary_and_a_place_over_a_thousand_are_counted() {
    assert_southern(&[
        ("Slavi se 1700. godišnjica", "Slavi se tisuću sedamstota godišnjica"),
        ("Danas je 1100. obljetnica", "Danas je tisuću stota obljetnica"),
        ("na 1700. godišnjicu", "na tisuću sedamstotu godišnjicu"),
        ("na 1050. mjestu", "na tisuću pedesetom mjestu"),
        ("Rođeno je 1000. dijete", "Rođeno je tisućito dijete"),
        ("1000. korisnik", "tisućiti korisnik"),
        ("Nakon 1000. nastupa", "Nakon tisućitog nastupa"),
        ("Odigrana je 1000. predstava", "Odigrana je tisućita predstava"),
        ("On je naš 2000. član", "On je naš dvije tisućiti član"),
        ("Ronaldo se približava 1000. golu", "Ronaldo se približava tisućitom golu"),
        // Still the year
        ("Godine 2000. mjesto je raslo", "Godine dvije tisućite mjesto je raslo"),
        ("Od 1500. član je hanze", "Od tisuću petstote član je hanze"),
        ("Klub je 1995. osnovan", "Klub je tisuću devetsto devedeset pete osnovan"),
        ("1995. godišnji odmor", "tisuću devetsto devedeset pete godišnji odmor"),
        ("Već 1800. mjesto je imalo crkvu", "Već tisuću osamstote mjesto je imalo crkvu"),
        ("Klub je 1950. obljetnicu proslavio", "Klub je tisuću devetsto pedesete obljetnicu proslavio"),
        ("Sud je 2000. korisniku odobrio", "Sud je dvije tisućite korisniku odobrio"),
        ("Održali su svoj 2000. koncert", "Održali su svoj dvije tisućiti koncert"),
    ]);
}

/// ISSUES.md I-156: *8:30-16:00* was two times with nothing between them.
#[test]
fn a_range_of_clock_times_with_a_hyphen() {
    let b = &brk();
    let from_eight = &format!("osam{b}trideset do šesnaest{b}nula nula");
    let from_nine = &format!("devet{b}nula nula do sedamnaest{b}nula nula");
    assert_southern(&[
        ("Radno vrijeme 8:30-16:00", &format!("Radno vrijeme {from_eight}")),
        ("radi 9:00-17:00", &format!("radi {from_nine}")),
        ("radi 09:00-17:00", &format!("radi {from_nine}")),
        ("radi 09:00–17:00", &format!("radi {from_nine}")),
        ("radi 9.00-17.00 sati", &format!("radi {from_nine} sati")),
        ("od 9.00-17.00", &format!("od {from_nine}")),
        ("Radno vrijeme 9.00-17.00", &format!("Radno vrijeme {from_nine}")),
        ("Radno vrijeme 8.30-16.00 i 9.00-17.00", &format!("Radno vrijeme {from_eight} i {from_nine}")),
        ("od 7.30-20 sati", &format!("od sedam{b}trideset do dvadeset sati")),
        ("0:00-24:00", &format!("nula{b}nula nula do dvadeset četiri{b}nula nula")),
        ("Radno vrijeme: 8.30-16.00", &format!("Radno vrijeme: {from_eight}")),
        ("od 8.30–16:00", &format!("od {from_eight}")),
        ("od 7:30-20 sati", &format!("od sedam{b}trideset do dvadeset sati")),
        ("od 7.30-20h", &format!("od sedam{b}trideset do dvadeset h")),
        ("od 9.00–17.00 s prekidom", &format!("od {from_nine} s prekidom")),
        ("8.30–16.00/9.00–17.00", &format!("{from_eight}/{from_nine}")),
        ("radi od 0.00-24.00", &format!("radi od nula{b}nula nula do dvadeset četiri{b}nula nula")),
        ("Sastanak 5.10. 9:00-17:00", &format!("Sastanak petog{b}desetog {from_nine}")),
        // Decimals, and two items
        ("oko 0.02-0.03 mg", "oko nula\u{2024}nula dva do nula\u{2024}nula tri mg"),
        ("od 1.50-2.50 m", "od jedan\u{2024}pedeset do dva\u{2024}pedeset m"),
        ("od 1.50-2.50 posto", "od jedan\u{2024}pedeset do dva\u{2024}pedeset posto"),
        ("Od 2.40-3.50 ha", "Od dva\u{2024}četrdeset do tri\u{2024}pedeset ha"),
        ("CI 1.07–1.19", "CI jedan\u{2024}nula sedam do jedan\u{2024}devetnaest"),
        ("20.15-20.30 sekundi", "dvadeset\u{2024}petnaest do dvadeset\u{2024}trideset sekundi"),
        (
            "Rezultat setova 21:18-21:15",
            &format!("Rezultat setova dvadeset jedan{b}osamnaest-dvadeset jedan{b}petnaest"),
        ),
        ("5:15-5:45-6:15", &format!("pet{b}petnaest-pet{b}četrdeset pet-šest{b}petnaest")),
        ("8:30 - 16:00", &format!("osam{b}trideset - šesnaest{b}nula nula")),
    ]);
    let until_four = &format!("osem{b}trideset do šestnajst{b}nič nič");
    assert_slovenian(&[
        ("Odprto 8:30-16:00", &format!("Odprto {until_four}")),
        ("od 8:00-16:00", "od osmih do šestnajstih"),
        ("od 8:30-16:00", &format!("od osmih{b}trideset do šestnajstih")),
        ("od 8:00-16:00 ure", "od osme do šestnajste ure"),
        ("ob 8:00-9:00 uri", "ob osmi do deveti uri"),
        ("med 8.30-10.00", &format!("med osmo{b}trideset in deseto")),
        ("Odprta je med 8:00-10:00.", "Odprta je med osmo in deseto."),
        ("Delovni čas: 8.00-16.00", &format!("Delovni čas: osem{b}nič nič do šestnajst{b}nič nič")),
        ("Odprto od 08.00-16.00 ure", "Odprto od osme do šestnajste ure"),
        ("od 7.30-20. ure", &format!("od sedmih{b}trideset do dvajsete ure")),
        ("od 0.00-24.00", &format!("od nič{b}nič nič do štiriindvajset{b}nič nič")),
        (
            "Seja bo 5.10. 17:00-19:00 v sobi",
            &format!("Seja bo petega{b}desetega sedemnajst{b}nič nič do devetnajst{b}nič nič v sobi"),
        ),
        ("od 5.10-12.10. v galeriji", &format!("od petega{b}desetega do dvanajstega{b}desetega v galeriji")),
        ("od 1.50–2.50 evra", "od ena\u{2024}petdeset do dva\u{2024}petdeset evra"),
        ("od 1.50-2.50 milijona evrov", "od ena\u{2024}petdeset do dva\u{2024}petdeset milijona evrov"),
        ("Čas 10.05-10.15 sekunde", "Čas deset\u{2024}nič pet do deset\u{2024}petnajst sekunde"),
        ("od 18:30-19:30 ure", &format!("od osemnajst{b}trideset do devetnajste ure in trideset minut")),
        ("od 1.50-2.50 evra", "od ena\u{2024}petdeset do dva\u{2024}petdeset evra"),
        ("od 0.02-0.03 mg", "od nič\u{2024}nič dva do nič\u{2024}nič tri mg"),
    ]);
}

/// ISSUES.md I-157: *Stavak 1. primjenjuje se* was *stavak prvo primjenjuje se*.
#[test]
fn an_ordinal_behind_the_part_of_a_law_agrees_with_it() {
    assert_southern(&[
        ("Stavak 1. primjenjuje se", "Stavak prvi primjenjuje se"),
        ("Članak 5. mijenja se", "Članak peti mijenja se"),
        ("U članku 12. nalaze se", "U članku dvanaestom nalaze se"),
        ("iz članka 5. stavka 2. ovoga zakona", "iz članka petog stavka drugog ovoga zakona"),
        ("u skladu s člankom 5. stavkom 2. ove odluke", "u skladu s člankom petim stavkom drugim ove odluke"),
        ("Stavci 1., 2. i 3. primjenjuju se", "Stavci prvi, drugi i treći primjenjuju se"),
        ("iz članaka 5. i 6. ovoga zakona", "iz članaka petog i šestog ovoga zakona"),
        ("Primjenjuju se članci 8. i 9.", "Primjenjuju se članci osmi i deveti."),
        ("Točka 3. briše se", "Točka treća briše se"),
        ("u točkama 1. i 2. navodi se", "u točkama prvoj i drugoj navodi se"),
        ("članka 17. stavka 2. trećeg podstavka", "članka sedamnaestog stavka drugog trećeg podstavka"),
        ("Stavka 1. omogućio je popust", "Stavka prva omogućio je popust"),
        ("poglavlje 3. govori o tome", "poglavlje treće govori o tome"),
        ("U poglavlju 5. opisan je postupak", "U poglavlju petom opisan je postupak"),
        ("otvorila je poglavlja 23. i 24. lani", "otvorila je poglavlja dvadeset treće i dvadeset četvrto lani"),
        ("Na osnovu člana 5. direktor odlučuje", "Na osnovu člana petog direktor odlučuje"),
        ("Podložno stavku 2. ovog članka", "Podložno stavku drugom ovog članka"),
        ("u člancima 5. i 6. ovoga zakona", "u člancima petom i šestom ovoga zakona"),
        ("propisano člancima 5. i 6. ovoga zakona", "propisano člancima petim i šestim ovoga zakona"),
        ("u članku 5. Zakona o radu", "u članku petom Zakona o radu"),
        ("U članku 5. stavci 1. i 2. mijenjaju se", "U članku petom stavci prvi i drugi mijenjaju se"),
        (
            "Na temelju članka 5. stavka 1. točke 3. i 4. ovog Zakona",
            "Na temelju članka petog stavka prvog točke treće i četvrte ovog Zakona",
        ),
        ("U zakonu iz 2014. članak 5. glasi", "U zakonu iz dvije tisuće četrnaeste članak peti glasi"),
        ("U gore navedenim člancima 5. i 6. propisane su", "U gore navedenim člancima petom i šestom propisane su"),
        ("Članci 5. do 7. i 9. do 12. brišu se", "Članci peti do sedmi i deveti do dvanaesti brišu se"),
        ("Točke od 1. do 5. brišu se", "Točke od prve do pete brišu se"),
        ("U člancima od 5. do 9. opisan je", "U člancima od petog do devetog opisan je"),
        ("Prema članku 5., radnik ima pravo", "Prema članku petom, radnik ima pravo"),
        ("Prema članku 230. KZ-a", "Prema članku dvjesto tridesetom KZ-a"),
        ("Prema članku 1061. ovog zakona", "Prema članku tisuću šezdeset prvom ovog zakona"),
        ("Na osnovu čl. 5. i 6. ovog zakona", "Na osnovu čl. petog i šestog ovog zakona"),
        ("U Prilogu 1. točka 3. mijenja se", "U Prilogu prvom točka treća mijenja se"),
        (
            "u točkama 3.1., 3.2. i 3.3. ovog priloga",
            "u točkama tri\u{2024}jedan., tri\u{2024}dva i tri\u{2024}tri ovog priloga",
        ),
        // Serbian writes no period before the comma
        ("U stavovima 1, 2. i 3. ovog člana", "U stavovima prvom, drugom i trećem ovog člana"),
        ("stavovi 3, 4. i 5. postaju", "stavovi treći, četvrti i peti postaju"),
        // The end of a sentence
        ("Vidi članak 5. Danas je sunčano", "Vidi članak peti. Danas je sunčano"),
        // The number counts what stands behind it
        ("2. stavak 5. simfonije", "drugi stavak pete simfonije"),
        ("iz prvog stavka 5. simfonije", "iz prvog stavka pete simfonije"),
        ("član 3. bataljona", "član trećeg bataljona"),
        ("član 4. gardijske brigade", "član četvrte gardijske brigade"),
        ("završni stavak 9. simfonije", "završni stavak devete simfonije"),
        ("glavna točka 12. sjednice", "glavna točka dvanaeste sjednice"),
        ("odlomak 5. poglavlja romana", "odlomak petog poglavlja romana"),
        ("uvodni članak 3. broja", "uvodni članak trećeg broja"),
        ("Prema članku 76. godišnji odmor", "Prema članku sedamdeset šestom godišnji odmor"),
        ("Glavna točka 12. redovite sjednice", "Glavna točka dvanaeste redovite sjednice"),
        ("Bio je član 5. eskadrile", "Bio je član pete eskadrile"),
        ("Članovi 2. smjene dolaze", "Članovi druge smjene dolaze"),
        ("točka 7. listopada", "točka sedmog listopada"),
        // A verb alone, a rank and a ruler
        ("Marija je 3. došla na cilj", "Marija je treća došla na cilj"),
        ("Klub kao 3. ulazi u doigravanje", "Klub kao treći ulazi u doigravanje"),
        ("Od 1. zatvara se cesta", "Od prvog zatvara se cesta"),
        ("Karlo 5. bio je car", "Karlo peti bio je car"),
        ("Elizabeta 2. umrla je lani", "Elizabeta druga umrla je lani"),
        ("Odbor Parlamenta 5. primjećuje da", "Odbor Parlamenta pet primjećuje da"),
        ("7. naglašava važnost", "sedam naglašava važnost"),
        ("54. smatra da je", "pedeset četiri smatra da je"),
    ]);
    for language in [Serbian, Bosnian] {
        for (text, expected) in [
            ("Stav 2. briše se", "Stav drugi briše se"),
            ("u članu 5. stavu 2. ovog zakona", "u članu petom stavu drugom ovog zakona"),
            ("iz tačke 3. ovog člana", "iz tačke treće ovog člana"),
            ("Stavovi 2. i 3. brišu se", "Stavovi drugi i treći brišu se"),
            ("U stavu 2. riječi", "U stavu drugom riječi"),
            ("u stavci 2. računa", "u stavci drugoj računa"),
            // stavka, an item: the paragraph is stav
            ("Kliknite na stavku 3. u meniju", "Kliknite na stavku treću u meniju"),
            ("Pogledajte stavke 3. i 4. na računu", "Pogledajte stavke treću i četvrtu na računu"),
            ("Podložno stavku 2. ovog člana", "Podložno stavku drugom ovog člana"),
            ("Pod stavkom 4. navedeni su prihodi", "Pod stavkom četvrtom navedeni su prihodi"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?} {text}");
        }
    }
}

/// ISSUES.md I-158: *školska 2023./2024. godina* was *trećih, četvrtih godina*.
#[test]
fn godina_behind_a_year_is_the_nominative() {
    let b = &brk();
    assert_southern(&[
        ("Nova 2011. godina", "Nova dvije tisuće jedanaesta godina"),
        (
            "Nova školska 2023./2024. godina",
            &format!("Nova školska dvije tisuće dvadeset treća{b}dvije tisuće dvadeset četvrta godina"),
        ),
        ("početkom 1990. godina", "početkom tisuću devetsto devedesetih godina"),
        ("konac 80. godina", "konac osamdesetih godina"),
        ("do 80. godina", "do osamdesetih godina"),
        ("od 1960-1970. godina", "od tisuću devetsto šezdesetih do tisuću devetsto sedamdesetih godina"),
        ("Njegova 40. godina bila je teška", "Njegova četrdeseta godina bila je teška"),
        ("80. godina prošlog stoljeća bio je poznat", "osamdesetih godina prošlog stoljeća bio je poznat"),
        ("Izgrađena je 70. godina prošlog stoljeća", "Izgrađena je sedamdesetih godina prošlog stoljeća"),
        (
            "2010. i 2020. godina bile su rekordne",
            "dvije tisuće deseta i dvije tisuće dvadeseta godina bile su rekordne",
        ),
        ("Kad je počela 1990. godina", "Kad je počela tisuću devetsto devedeseta godina"),
        ("2. godina studija", "druga godina studija"),
    ]);
}

/// ISSUES.md I-159: *bez 1 krumpira* was *bez jedan krumpira*.
#[test]
fn nouns_spelled_like_verbs_are_counted() {
    assert_southern(&[
        ("bez 1 krumpira", "bez jednog krumpira"),
        ("od 1 poglavlja do kraja", "od jednog poglavlja do kraja"),
        ("za 1 postaju", "za jednu postaju"),
        ("od 1-2 krumpira", "od jednog do dva krumpira"),
        ("2 prodaje", "dvije prodaje"),
        ("nakon 2. udaje", "nakon druge udaje"),
        ("u 1. pobjedi sezone", "u prvoj pobjedi sezone"),
        ("Dobili su 31 milijardu", "Dobili su trideset jednu milijardu"),
        // A masculine genitive is no feminine nominative
        ("ukupno 71 leptira", "ukupno sedamdeset jedan leptira"),
        ("samo 1 došla je", "samo jedna došla je"),
        ("od ukupno 21 zemlje", "od ukupno dvadeset jedne zemlje"),
        ("od preostalih 21 poglavlja", "od preostalih dvadeset jednog poglavlja"),
        ("od 101 odluka", "od sto jedne odluka"),
        ("s 1 medaljom", "s jednom medaljom"),
        ("s 1 mrežom", "s jednom mrežom"),
        ("s 1 prijateljem", "s jednim prijateljem"),
        ("s 1 gradom", "s jednim gradom"),
        ("od 1 litra", "od jednog litra"),
        // Verbs
        ("grupu 1 karakteriziraju", "grupu jedan karakteriziraju"),
        ("Od 1 počinje", "Od jedan počinje"),
    ]);
}

/// ISSUES.md I-160: *Taj igrač 2 godine nije igrao* was *igrač dva godine*.
#[test]
fn one_and_two_behind_a_name_agree_with_a_noun() {
    assert_southern(&[
        ("Taj igrač 2 godine nije igrao", "Taj igrač dvije godine nije igrao"),
        ("Uređaj 2 godine jamstva", "Uređaj dvije godine jamstva"),
        ("Ekran 1 sekundu ostaje uključen", "Ekran jednu sekundu ostaje uključen"),
        ("igrač 1 pobjeđuje", "igrač jedan pobjeđuje"),
        ("igrač 2 postaje prvak", "igrač dva postaje prvak"),
        ("epizoda 2 počinje", "epizoda dva počinje"),
        ("igrač 1 dugo čeka", "igrač jedan dugo čeka"),
        ("Epizoda 2 serije", "Epizoda dva serije"),
        ("Terminal 2 zračne luke", "Terminal dva zračne luke"),
        ("Sezona 1 epizoda 2", "Sezona jedan epizoda dva"),
        ("U sezoni 1 epizodi 5", "U sezoni jedan epizodi pet"),
        ("Na primjer 1 jabuka", "Na primjer jedna jabuka"),
    ]);
}

/// ISSUES.md I-161: *22 °C→24 °C* was *°C→*, the sign without its name.
#[test]
fn a_unit_before_a_dash_or_an_arrow() {
    assert_eq!(
        numbers(Croatian, "22 °C→24 °C").replace("  ", " "),
        "dvadeset dva stupnja Celzija → dvadeset četiri stupnja Celzija"
    );
    assert_eq!(numbers(Croatian, "samo 50%— kaže"), "samo pedeset posto — kaže");
}

/// ISSUES.md I-162: *Temperature od 5.3. do 10.3.* were decimals.
#[test]
fn a_date_behind_what_is_measured() {
    let b = &brk();
    assert_southern(&[
        (
            "Temperature od 5.3. do 10.3. bile su niske",
            &format!("Temperature od petog{b}trećeg do desetog{b}trećeg bile su niske"),
        ),
        ("Verzija je 5.3. objavljena", &format!("Verzija je petog{b}trećeg objavljena")),
        ("Vrijednost 31.12. iznosila je", &format!("Vrijednost trideset prvog{b}dvanaestog iznosila je")),
        ("Ocjena je 4.5.", "Ocjena je četiri\u{2024}pet."),
        ("Magnituda je bila 4.5. po Richteru", "Magnituda je bila četiri\u{2024}pet po Richteru"),
        ("s prosjekom od 3.8.", "s prosjekom od tri\u{2024}osam."),
        ("Vrijednost iznosi 4.8. i raste", "Vrijednost iznosi četiri\u{2024}osam i raste"),
    ]);
    assert_slovenian(&[
        ("Različica je 5.3. objavljena", &format!("Različica je petega{b}tretjega objavljena")),
        ("Ocena je 4.5.", "Ocena je štiri\u{2024}pet."),
        ("Različica je 3.2. in je na voljo", "Različica je tri\u{2024}dve in je na voljo"),
        ("Glejte poglavji 4.8. in 5.1. tega dela", "Glejte poglavji štiri\u{2024}osem in pet\u{2024}ena tega dela"),
        ("Ocena znaša 4.8. in raste", "Ocena znaša štiri\u{2024}osem in raste"),
    ]);
}

/// ISSUES.md I-163: *5. a i 5. b razreda* was *pet a i petog b razreda*.
#[test]
fn classes_with_letters_share_their_noun() {
    let b = &brk();
    assert_southern(&[
        ("učenici 5. a i 5. b razreda", "učenici petog a i petog b razreda"),
        ("u 4.a i 4.b razredu", "u četvrtom a i četvrtom b razredu"),
        ("5. a, b i c razred", "peti a, b i c razred"),
        ("u 1. a, u 1. b i u 1. c razredu", "u prvom a, u prvom b i u prvom c razredu"),
        ("od 5. a do 6. razreda", "od petog a do šestog razreda"),
        ("u 5. a i u 5. b razredu", "u petom a i u petom b razredu"),
        ("5.a/5.b razred", &format!("peti a{b}peti b razred")),
    ]);
    assert_slovenian(&[
        ("učenci 5. a in 5. b razreda", "učenci petega a in petega b razreda"),
        ("v 4.a in 4.b razredu", "v četrtem a in četrtem b razredu"),
        ("v 5. a in v 5. b razredu", "v petem a in v petem b razredu"),
        ("6. č razred", "šesti č razred"),
        ("Bil je v 1. v razredu", "Bil je v ena v razredu"),
    ]);
}

/// ISSUES.md I-164: only the last of two seasons was read as one.
#[test]
fn several_seasons() {
    let b = &brk();
    assert_southern(&[
        (
            "u sezoni 2019./20. i 2020./21. igrao je",
            &format!(
                "u sezoni dvije tisuće devetnaestoj{b}dvadesetoj i dvije tisuće dvadesetoj{b}dvadeset prvoj igrao je"
            ),
        ),
        (
            "u 2013./14. i 2014./15. sezoni",
            &format!("u dvije tisuće trinaestoj{b}četrnaestoj i dvije tisuće četrnaestoj{b}petnaestoj sezoni"),
        ),
        ("u sezoni 2020/21. igrao je", "u sezoni dvije tisuće dvadeset/dvadeset prvoj igrao je"),
        ("Sezona 2020/21. počela je", "Sezona dvije tisuće dvadeset/dvadeset prva počela je"),
        ("Od 1998-99. igrao je", "Od tisuću devetsto devedeset osam-devedeset devete igrao je"),
        // A day behind a year is another phrase
        ("2010., 5. i 6. svibnja", "dvije tisuće deset., petog i šestog svibnja"),
    ]);
    assert_slovenian(&[(
        "v sezoni 2019./20. in 2020./21. je igral",
        &format!("v sezoni dva tisoč devetnajst{b}dvajset in dva tisoč dvajset{b}enaindvajset je igral"),
    )]);
}

/// ISSUES.md I-165: *2-2,5 metrov* was *dve do dve celi pet metrov*.
#[test]
fn a_slovenian_range_with_a_decimal_has_the_nouns_gender() {
    assert_slovenian(&[
        ("2-2,5 metrov", "dva do dve celi pet metrov"),
        ("2–2,5 dni", "dva do dve celi pet dni"),
        ("1-1,5 let", "eno do ena cela pet let"),
        ("2-2,5 mest", "dve do dve celi pet mest"),
        ("2-2,5 ur", "dve do dve celi pet ur"),
        ("2-2,5 kubičnih metrov", "dva do dve celi pet kubičnih metrov"),
        ("2-2,5 meritev", "dve do dve celi pet meritev"),
        ("1-1,5 uro", "eno do ena cela pet uro"),
        ("1-1,5 ure", "ena do ena cela pet ure"),
    ]);
}

/// ISSUES.md I-166: *za 1-1,5 godinu* was *za jedan do jedan zarez pet godinu*.
#[test]
fn a_range_with_a_decimal_before_the_accusative() {
    assert_southern(&[
        ("za 1-1,5 godinu", "za jednu do jedan zarez pet godinu"),
        ("na 1-1,5 stranicu", "na jednu do jedan zarez pet stranicu"),
        ("1-1,5 godine", "jedna do jedan zarez pet godine"),
    ]);
}

/// ISSUES.md I-167: *10%-20%* had nothing between the two numbers.
#[test]
fn a_range_with_the_unit_on_both_numbers() {
    for (text, expected) in [
        ("Popust 10%-20%", "Popust deset posto do dvadeset posto"),
        ("5 °C–10 °C", "pet stupnjeva Celzija do deset stupnjeva Celzija"),
        ("17°–19°C", "sedamnaest stupnjeva do devetnaest stupnjeva Celzija"),
        ("1,5%-2%", "jedan zarez pet posto do dva posto"),
        ("-5 °C-10 °C", "minus pet stupnjeva Celzija do deset stupnjeva Celzija"),
        ("1000 °C-1200 °C", "tisuću stupnjeva Celzija do tisuću dvjesto stupnjeva Celzija"),
        // Two shares, no range
        ("u omjeru 10%-20%", "u omjeru deset posto-dvadeset posto"),
        ("Omjer je 10%-20%", "Omjer je deset posto-dvadeset posto"),
        ("od –10 °C–5 °C", "od minus deset stupnjeva Celzija do pet stupnjeva Celzija"),
        // Not the greater: no range
        ("20%-10%", "dvadeset posto-deset posto"),
    ] {
        assert_eq!(numbers(Croatian, text).replace("  ", " "), expected, "{text}");
    }
    assert_slovenian(&[
        ("5 °C–10 °C", "pet stopinj Celzija do deset stopinj Celzija"),
        ("od 5 %-10 %", "od petih odstotkov do desetih odstotkov"),
        ("med 5 °C-10 °C", "med petimi stopinjami Celzija in desetimi stopinjami Celzija"),
        ("Razmerje je 30 %-70 %", "Razmerje je trideset odstotkov-sedemdeset odstotkov"),
    ]);
}

/// ISSUES.md I-169: the last letters of *problem, tim, razlog, uloga* are an ending's
/// too: *1. problem* was *prvem problem*.
#[test]
fn a_noun_whose_last_letters_look_like_an_ending() {
    assert_southern(&[
        ("1. problem", "prvi problem"),
        ("1. tim", "prvi tim"),
        ("2. razlog", "drugi razlog"),
        ("1. broj", "prvi broj"),
        ("1. dom", "prvi dom"),
        ("5. stih", "peti stih"),
        ("1. arheolog", "prvi arheolog"),
        ("1. uloga", "prva uloga"),
        ("1. zima", "prva zima"),
        ("1. drama", "prva drama"),
        ("gledatelji 2. programa", "gledatelji drugog programa"),
        ("2. riječi", "druge riječi"),
        // The endings themselves
        ("s 1. problemom", "s prvim problemom"),
        ("s 1. kombinacijom", "s prvom kombinacijom"),
        ("u 90. godinama", "u devedesetim godinama"),
        ("u 1. ligama", "u prvim ligama"),
        ("do 3. mojeg pokušaja", "do trećeg mojeg pokušaja"),
    ]);
}

/// Checks readings in which " ¦ " stands for the short pause and a "·" for the one dot
/// leader.
fn assert_marked(cases: &[(Language, &str, &str)]) {
    for (language, text, expected) in cases {
        let words = numbers(*language, text).split_whitespace().collect::<Vec<_>>().join(" ");
        let words = words.replace(MINOR_BREAK_MARK, "¦").replace('\u{2024}', "·").replace(LETTER_CODE_MARK, "");
        assert_eq!(words, *expected, "{language:?} {text}");
    }
}

/// What the third review of 2026-12-25 found in the readings of I-155 to I-160: a label,
/// a ruler and a rank by the words on both sides.
#[test]
fn labels_rulers_and_ranks_by_the_words_around_them() {
    assert_marked(&[
        (
            Croatian,
            "Iza članka 5. dodaju se članci 5.a, 5.b i 5.c koji glase:",
            "Iza članka petog dodaju se članci peti a, peti b i peti c koji glase:",
        ),
        (Croatian, "Svaki 5. traži novi posao.", "Svaki peti traži novi posao."),
        (Croatian, "Nedostaje stavka 3. na računu.", "Nedostaje stavka treća na računu."),
        (
            Croatian,
            "Koncert je u Tvornici kulture, Šubićeva 2, 3. i 4. ožujka u 20 sati.",
            "Koncert je u Tvornici kulture, Šubićeva dva, trećeg i četvrtog ožujka u dvadeset sati.",
        ),
        (Croatian, "Kao 2. nastupa Hrvatska.", "Kao druga nastupa Hrvatska."),
        (Croatian, "Najmlađi član 1. postave Dinama zabio je gol.", "Najmlađi član prve postave Dinama zabio je gol."),
        (Croatian, "Klub 2 sezone nije pobijedio.", "Klub dvije sezone nije pobijedio."),
        (Croatian, "Polazna točka 2. staze nalazi se kod crkve.", "Polazna točka druge staze nalazi se kod crkve."),
        (Croatian, "Marija 12. ima ispit.", "Marija dvanaestog ima ispit."),
        (Croatian, "Sažetak poglavlja 3. i 4. udžbenika.", "Sažetak poglavlja trećeg i četvrtog udžbenika."),
        (Croatian, "Apartman s 1 kupaonicom.", "Apartman s jednom kupaonicom."),
        (Croatian, "U prilogu 2. prikazan je obrazac.", "U prilogu drugom prikazan je obrazac."),
        (
            Croatian,
            "Prema članku 5. Općih uvjeta poslovanja kupac može otkazati narudžbu.",
            "Prema članku petom Općih uvjeta poslovanja kupac može otkazati narudžbu.",
        ),
        (
            Croatian,
            "Od 15. do 20. vrijedi popust na sve knjige.",
            "Od petnaestog do dvadesetog vrijedi popust na sve knjige.",
        ),
        (
            Croatian,
            "Prema čl. 118. st. 1. KZ-a kazna je 5 godina.",
            "Prema čl. sto osamnaestom st. prvom KZ-a kazna je pet godina.",
        ),
        (Croatian, "Stranke su nervozne pred 2. rundom izbora.", "Stranke su nervozne pred drugom rundom izbora."),
        (Croatian, "U poglavlju 3. dana je analiza rezultata.", "U poglavlju trećem dana je analiza rezultata."),
        (Croatian, "Trg Ivana Pavla 2. nalazi se u centru.", "Trg Ivana Pavla drugog nalazi se u centru."),
        (Croatian, "Prilozi 2.a i 2.b sadrže popis.", "Prilozi drugi a i drugi b sadrže popis."),
        (Croatian, "Članci 5.a, 6.b i 7. mijenjaju se.", "Članci peti a, šesti b i sedmi mijenjaju se."),
        (Croatian, "Vodi Zubčić, 2. slijedi Kristoffersen.", "Vodi Zubčić, drugi slijedi Kristoffersen."),
        (Croatian, "Janica Kostelić 3. ulazi u drugu vožnju.", "Janica Kostelić treći ulazi u drugu vožnju."),
        (Croatian, "Svaki 3. misli da je sretan.", "Svaki treći misli da je sretan."),
        (Croatian, "Sporna stavka 3. iznosi 500 eura.", "Sporna stavka treća iznosi petsto eura."),
        (Croatian, "Na računu stavka 3. nije točna.", "Na računu stavka treća nije točna."),
        (Croatian, "Na temelju stavka 1. ispitanik ima pravo.", "Na temelju stavka prvog ispitanik ima pravo."),
        (
            Croatian,
            "Ordinacija je na adresi Ilica 5, 6. i 7. kat.",
            "Ordinacija je na adresi Ilica pet, šesti i sedmi kat.",
        ),
        (
            Croatian,
            "Predstava je u dvorani 2, 3. i 4. ožujka.",
            "Predstava je u dvorani dva, trećeg i četvrtog ožujka.",
        ),
        (Croatian, "Kao 1. nastupa Lana Jurčević.", "Kao prva nastupa Lana Jurčević."),
        (Croatian, "Kao 3. nastupa Marko.", "Kao treći nastupa Marko."),
        (Croatian, "Član 3. selekcije kluba", "Član treće selekcije kluba"),
        (Croatian, "Ivan 5. je slobodan.", "Ivan petog je slobodan."),
        (Croatian, "Papa Ivan Pavao 2. dolazi.", "Papa Ivan Pavao drugi dolazi."),
        (Croatian, "Smrt Elizabete 2. bila je šok.", "Smrt Elizabete druge bila je šok."),
        (Croatian, "Za vladavine Karla 5. bila su dva rata.", "Za vladavine Karla petog bila su dva rata."),
        (
            Croatian,
            "s 1 šalicom mlijeka, s 1 kamerom, s 1 bocom, s 1 terasom, s 1 mečom",
            "s jednom šalicom mlijeka, s jednom kamerom, s jednom bocom, s jednom terasom, s jednim mečom",
        ),
        (Croatian, "U dodatku 2. prikazani su rezultati.", "U dodatku drugom prikazani su rezultati."),
        (Croatian, "Boli me u glavi 3. dan.", "Boli me u glavi treći dan."),
        (Croatian, "Prema točki 3. Zaključka Vlade", "Prema točki trećoj Zaključka Vlade"),
        (Croatian, "Između 5. i 10. stiže plaća.", "Između petog i desetog stiže plaća."),
        (Croatian, "Članci 3. i 4. prestaju važiti.", "Članci treći i četvrti prestaju važiti."),
        (Croatian, "U čl. 5. st. 2. Zakona o radu", "U čl. petom st. drugom Zakona o radu"),
        (
            Croatian,
            "s 2. dozom cjepiva, pred 5. sjednicom, pred 1. etapom, sa 7. razinom, s 2. ulogom",
            "s drugom dozom cjepiva, pred petom sjednicom, pred prvom etapom, sa sedmom razinom, s drugom ulogom",
        ),
    ]);
}

/// ... in those of I-156 and I-161 to I-168: two dates that a dash joins, a time behind a
/// date, the shares of a whole and the scores of sets.
#[test]
fn ranges_of_dates_and_shares_are_told_from_times() {
    assert_marked(&[
        (
            Croatian,
            "Studenti 3. i 4. godina studija dobili su stipendije.",
            "Studenti trećih i četvrtih godina studija dobili su stipendije.",
        ),
        (
            Croatian,
            "Stjepan je 1000. okrunjen za prvog ugarskog kralja.",
            "Stjepan je tisućite okrunjen za prvog ugarskog kralja.",
        ),
        (Croatian, "Posjed lopte: 45%-55%", "Posjed lopte: četrdeset pet posto-pedeset pet posto"),
        (Croatian, "Prosječna ocjena je 4.5. od mogućih 5.", "Prosječna ocjena je četiri·pet od mogućih pet."),
        (
            Croatian,
            "Rezultat po setovima: 21:18-19:21",
            "Rezultat po setovima: dvadeset jedan ¦ osamnaest-devetnaest ¦ dvadeset jedan",
        ),
        (
            Croatian,
            "Pomrčina Sunca trajala je od 17.36–19.24.",
            "Pomrčina Sunca trajala je od sedamnaest ¦ trideset šest do devetnaest ¦ dvadeset četiri.",
        ),
        (Croatian, "Slike 5.10–5.12. prikazuju presjek.", "Slike pet·deset do pet·dvanaest prikazuju presjek."),
        (
            Croatian,
            "Festival traje od 5.10.-15.10. u Zagrebu.",
            "Festival traje od petog ¦ desetog do petnaestog ¦ desetog u Zagrebu.",
        ),
        (
            Croatian,
            "Radno vrijeme: pon-pet 8.00-16.00, sub 8.00-13.00",
            "Radno vrijeme: pon-pet osam ¦ nula nula do šesnaest ¦ nula nula, sub osam ¦ nula nula do trinaest ¦ nula nula",
        ),
        (
            Croatian,
            "Sastanak je u petak 5.10. 18.00-19.00 sati.",
            "Sastanak je u petak petog ¦ desetog osamnaest ¦ nula nula do devetnaest ¦ nula nula sati.",
        ),
        (Croatian, "Radi od 8h-16h.", "Radi od osam h do šesnaest h."),
        (Croatian, "U verzijama 3.1. i 3.2. postoji greška.", "U verzijama tri·jedan i tri·dva postoji greška."),
        (Croatian, "Instagram profil skupio je 1000. pratitelja.", "Instagram profil skupio je tisućitog pratitelja."),
        (Croatian, "Osvojio je 1000. bod u karijeri.", "Osvojio je tisućiti bod u karijeri."),
        (Croatian, "sa studentima 1. i 2. godina", "sa studentima prvih i drugih godina"),
        (Croatian, "To je 3. godina zaredom.", "To je treća godina zaredom."),
        (Croatian, "Leif Erikson je 1000. otkrio Ameriku.", "Leif Erikson je tisućite otkrio Ameriku."),
        (Croatian, "Vikinzi 1000. stižu u Ameriku.", "Vikinzi tisućite stižu u Ameriku."),
        (Croatian, "Prije 1000. crkva je bila drvena.", "Prije tisućite crkva je bila drvena."),
        (Croatian, "Osvojio je 1000. koš.", "Osvojio je tisućiti koš."),
        (Croatian, "Omjer (30%-70%)", "Omjer (trideset posto-sedamdeset posto)"),
        (Croatian, "Izgubio je izbore 48%-52%.", "Izgubio je izbore četrdeset osam posto-pedeset dva posto."),
        (Croatian, "Vlažnost 10%-90%", "Vlažnost deset posto do devedeset posto"),
        (Croatian, "Ocjena je 4.5. na temelju 200 recenzija.", "Ocjena je četiri·pet na temelju dvjesto recenzija."),
        (Croatian, "S prosjekom od 4.5. prošao je.", "S prosjekom od četiri·pet prošao je."),
        (Croatian, "Verzija je 5.3. objavljena.", "Verzija je petog ¦ trećeg objavljena."),
        (
            Croatian,
            "Zagreb - Nexe 28:25 (14:12-14:13)",
            "Zagreb - Nexe dvadeset osam:dvadeset pet (četrnaest ¦ dvanaest-četrnaest ¦ trinaest)",
        ),
        (Croatian, "Subotom (8:00-12:00)", "Subotom (osam ¦ nula nula do dvanaest ¦ nula nula)"),
        (Croatian, "Vlak vozi od 6.17–7.42.", "Vlak vozi od šest ¦ sedamnaest do sedam ¦ četrdeset dva."),
        (Croatian, "Tablice 2.10–2.12. sadrže podatke.", "Tablice dva·deset do dva·dvanaest sadrže podatke."),
        (
            Croatian,
            "RR 1.05, 95% CI 1.02–1.08.",
            "RR jedan·nula pet, devedeset pet posto CI jedan·nula dva do jedan·nula osam.",
        ),
        (Croatian, "5.10.–15.10. u Zagrebu", "petog ¦ desetog do petnaestog ¦ desetog u Zagrebu"),
        (
            Croatian,
            "Prijave se primaju od 1.9.-30.9.",
            "Prijave se primaju od prvog ¦ devetog do tridesetog ¦ devetog.",
        ),
        (
            Croatian,
            "1.10.2026.-31.12.2026.",
            "prvog ¦ desetog ¦ dvije tisuće dvadeset šeste do trideset prvog ¦ dvanaestog ¦ dvije tisuće dvadeset šeste.",
        ),
        (Croatian, "od 1.9-30.9. u Zagrebu", "od prvog ¦ devetog do tridesetog ¦ devetog u Zagrebu"),
        (Croatian, "Razmak je od 1.5-2.5.", "Razmak je od jedan·pet do dva·pet."),
        (
            Croatian,
            "Radno vrijeme od ponedjeljka do petka: 8.00-16.00",
            "Radno vrijeme od ponedjeljka do petka: osam ¦ nula nula do šesnaest ¦ nula nula",
        ),
        (Croatian, "u terminu 9.00-13.00", "u terminu devet ¦ nula nula do trinaest ¦ nula nula"),
        (
            Croatian,
            "Pon-pet 08.00-20.00, sub. 08.00-13.00",
            "Pon-pet osam ¦ nula nula do dvadeset ¦ nula nula, sub. osam ¦ nula nula do trinaest ¦ nula nula",
        ),
        (Croatian, "Koncert je 5.10. 20.00 sati.", "Koncert je petog ¦ desetog dvadeset ¦ nula nula sati."),
        (
            Croatian,
            "Od 5.10. 8.00 do 6.10. 16.00",
            "Od petog ¦ desetog osam ¦ nula nula do šestog ¦ desetog šesnaest ¦ nula nula",
        ),
        (Croatian, "Od 5.10. 2.50 eura", "Od petog ¦ desetog dva·pedeset eura"),
        (Croatian, "od 7:30h-15:30h", "od sedam ¦ trideset h do petnaest ¦ trideset h"),
        (Croatian, "Krim - Olimpija 5.10. 28:25", "Krim - Olimpija petog ¦ desetog dvadeset osam:dvadeset pet"),
        (
            Croatian,
            "do 31.12. 24:00 na stranici",
            "do trideset prvog ¦ dvanaestog dvadeset četiri ¦ nula nula na stranici",
        ),
    ]);
}

/// ... in Serbian and Bosnian: a day before a verb, the first number of a list without its
/// period, Cyrillic labels.
#[test]
fn serbian_and_bosnian_days_before_a_verb() {
    assert_marked(&[
        (Serbian, "Od 5. do 12. održava se sajam knjiga.", "Od petog do dvanaestog održava se sajam knjiga."),
        (Serbian, "U nedelju 12. održava se maraton.", "U nedelju dvanaestog održava se maraton."),
        (
            Serbian,
            "Radimo od 8 do 16, 24. i 31. decembra od 8 do 12.",
            "Radimo od osam do šesnaest, dvadeset četvrtog i trideset prvog decembra od osam do dvanaest.",
        ),
        (Serbian, "Zvezda sa 1 mečom manje ima 20 bodova.", "Zvezda sa jednim mečom manje ima dvadeset bodova."),
        (Serbian, "Dugogodišnji član 1. postave Partizana.", "Dugogodišnji član prve postave Partizana."),
        (Serbian, "Član 1. uprave kluba podneo je ostavku.", "Član prve uprave kluba podneo je ostavku."),
        (Serbian, "Svaka osoba 2 karte.", "Svaka osoba dve karte."),
        (Serbian, "Од 7.30-14ч", "Од sedam ¦ trideset do četrnaest ч"),
        (
            Serbian,
            "Godina 2015. i 2016. bile su teške.",
            "Godina dve hiljade petnaesta i dve hiljade šesnaesta bile su teške.",
        ),
        (Serbian, "Od 1. do 10. važi popust.", "Od prvog do desetog važi popust."),
        (
            Serbian,
            "U sezoni 2023/2024. osvojili su kup.",
            "U sezoni dve hiljade dvadeset tri/dve hiljade dvadeset četvrtoj osvojili su kup.",
        ),
        (
            Serbian,
            "Program od 25.12-31.12.2026.",
            "Program od dvadeset petog ¦ dvanaestog do trideset prvog ¦ dvanaestog ¦ dve hiljade dvadeset šeste.",
        ),
        (
            Serbian,
            "Radno vreme: pon-pet 7.30-19.30, sub 8.00-14.00",
            "Radno vreme: pon-pet sedam ¦ trideset do devetnaest ¦ trideset, sub osam ¦ nula nula do četrnaest ¦ nula nula",
        ),
        (Serbian, "По члану 5. ЗОО-а купац има право на раскид.", "По члану petom ЗОО-а купац има право на раскид."),
        (Serbian, "Odredbe čl. 5–7. Zakona o radu.", "Odredbe čl. petog do sedmog Zakona o radu."),
        (Serbian, "На пример 1 јабука и 2 крушке.", "На пример jedna јабука и dve крушке."),
        (Serbian, "Чл. 5. ст. 2. т. 3. Закона о раду", "Чл. peti ст. drugi т. treća Закона о раду"),
        (Serbian, "Elizabeta 2. preminula je u Balmoralu.", "Elizabeta druga preminula je u Balmoralu."),
        (Serbian, "Od 1. do 15. menja se raspored.", "Od prvog do petnaestog menja se raspored."),
        (Serbian, "Između 5. i 12. održava se sajam.", "Između petog i dvanaestog održava se sajam."),
        (Serbian, "Od 5. održava se sajam.", "Od petog održava se sajam."),
        (Serbian, "Dana 5. održava se sednica.", "Dana petog održava se sednica."),
        (Serbian, "U petak 5. zatvara se most.", "U petak petog zatvara se most."),
        (Serbian, "U subotu 13. otvara se izložba.", "U subotu trinaestog otvara se izložba."),
        (Serbian, "Sutra 6. otvara se izložba.", "Sutra šestog otvara se izložba."),
        (Serbian, "Turnir se 12. održava u Tuzli.", "Turnir se dvanaestog održava u Tuzli."),
        (
            Serbian,
            "U finalnoj seriji je 1:1, 3. i 4. utakmica igraju se u Beogradu.",
            "U finalnoj seriji je jedan:jedan, treća i četvrta utakmica igraju se u Beogradu.",
        ),
        (Serbian, "Predstava je u sali 1, 5. i 6. marta.", "Predstava je u sali jedan, petog i šestog marta."),
        (Serbian, "Linija 2, 5. i 6. maja neće saobraćati.", "Linija dva, petog i šestog maja neće saobraćati."),
        (Serbian, "Trka Formule 1, 5. i 6. jula", "Trka Formule jedan, petog i šestog jula"),
        (Serbian, "Učenici 3, 4. i 5. razreda", "Učenici trećeg, četvrtog i petog razreda"),
        (Serbian, "u 3, 4. i 5. razredu", "u trećem, četvrtom i petom razredu"),
        (Serbian, "Kuvati do 1 minuta.", "Kuvati do jednog minuta."),
        (Serbian, "U trajanju od 31 minuta", "U trajanju od trideset jednog minuta"),
        (Serbian, "Nakon 1-2 minuta", "Nakon jednog do dva minuta"),
        (Serbian, "Najveća stavka 2. kvartala je plata.", "Najveća stavka drugog kvartala je plata."),
        (Serbian, "Prelomna tačka 2. seta", "Prelomna tačka drugog seta"),
        (
            Serbian,
            "Ključna tačka 1. poluvremena bio je crveni karton.",
            "Ključna tačka prvog poluvremena bio je crveni karton.",
        ),
        (Serbian, "Član 2. ekspedicije na Everest", "Član druge ekspedicije na Everest"),
        (Serbian, "Član 1. štafete Srbije", "Član prve štafete Srbije"),
        (Serbian, "Najbolji član 1. juniorske reprezentacije", "Najbolji član prve juniorske reprezentacije"),
        (Serbian, "Član 5. licence kluba.", "Član pete licence kluba."),
        (Serbian, "Naš tim 2 pobede i 3 poraza.", "Naš tim dve pobede i tri poraza."),
        (Serbian, "Svaki kupac 1 kesa gratis", "Svaki kupac jedna kesa gratis"),
        (Serbian, "Taj klub 2 sezone nije igrao.", "Taj klub dve sezone nije igrao."),
        (Serbian, "Od 1. do 10. traju prijave.", "Od prvog do desetog traju prijave."),
        (Serbian, "Od 15. važi novi red vožnje.", "Od petnaestog važi novi red vožnje."),
        (Serbian, "Do 15. traju prijave.", "Do petnaestog traju prijave."),
        (Serbian, "Od 15. počinju radovi.", "Od petnaestog počinju radovi."),
        (
            Serbian,
            "Sezona 2023/2024. je počela.",
            "Sezona dve hiljade dvadeset tri/dve hiljade dvadeset četvrta je počela.",
        ),
        (
            Serbian,
            "Od 28.10-30.10.2026.",
            "Od dvadeset osmog ¦ desetog do tridesetog ¦ desetog ¦ dve hiljade dvadeset šeste.",
        ),
        (Serbian, "Radno vreme šaltera: 7.30-19.30", "Radno vreme šaltera: sedam ¦ trideset do devetnaest ¦ trideset"),
        (Serbian, "Svakog dana 9.00-17.00", "Svakog dana devet ¦ nula nula do sedamnaest ¦ nula nula"),
        (Serbian, "Члана 246. КЗ-а Србије", "Члана dvesta četrdeset šestog КЗ-а Србије"),
        (Serbian, "čl. 5. do 7. Zakona", "čl. peti do sedmi Zakona"),
        (Serbian, "U članovima 5-7. Zakona o radu.", "U članovima petom do sedmom Zakona o radu."),
        (Serbian, "На пример 2 крушке", "На пример dve крушке"),
        (Serbian, "Чл. 5. ст. 2. тач. 3. Закона о раду", "Чл. peti ст. drugi тач. treća Закона о раду"),
        (Serbian, "Elizabeta 2. posetila je Beograd.", "Elizabeta druga posetila je Beograd."),
        (
            Serbian,
            "Kraljica Elizabeta 2. rođena je 1926. godine.",
            "Kraljica Elizabeta druga rođena je hiljadu devetsto dvadeset šeste godine.",
        ),
        (Serbian, "Tačka 1. dnevnog reda", "Tačka prva dnevnog reda"),
        (Bosnian, "Poslije 1 minuta isključite aparat.", "Poslije jednog minuta isključite aparat."),
        (
            Bosnian,
            "Jedina svijetla tačka 1. poluvremena bio je gol Džeke.",
            "Jedina svijetla tačka prvog poluvremena bio je gol Džeke.",
        ),
    ]);
}

/// ... and in Slovenian.
#[test]
fn slovenian_ranges_of_dates_hours_and_shares() {
    assert_marked(&[
        (
            Slovenian,
            "Zmagali smo 3:1, 5. in 6. tekma sta v torek.",
            "Zmagali smo tri:ena, peta in šesta tekma sta v torek.",
        ),
        (
            Slovenian,
            "Koncert bo v dvorani 2, 5. in 6. oktobra.",
            "Koncert bo v dvorani dve, petega in šestega oktobra.",
        ),
        (
            Slovenian,
            "Odprto od 7.30-12. in od 13.30-17. ure.",
            "Odprto od sedmih ¦ trideset do dvanajstih in od trinajstih ¦ trideset do sedemnajste ure.",
        ),
        (
            Slovenian,
            "Prijavite se do 31.12. 24:00 na spletni strani.",
            "Prijavite se do enaintridesetega ¦ dvanajstega štiriindvajset ¦ nič nič na spletni strani.",
        ),
        (
            Slovenian,
            "Vlak Ljubljana–Maribor: 6.12–8.48",
            "Vlak Ljubljana–Maribor: šest ¦ dvanajst do osem ¦ oseminštirideset",
        ),
        (
            Slovenian,
            "Prodajalna je odprta od 8.00-19.30 ure.",
            "Prodajalna je odprta od osme do devetnajste ure in trideset minut.",
        ),
        (Slovenian, "Zaprto med 12.00-13.00 uro.", "Zaprto med dvanajsto in trinajsto uro."),
        (Slovenian, "Posest žoge: 45 %-55 %", "Posest žoge: petinštirideset odstotkov-petinpetdeset odstotkov"),
        (
            Slovenian,
            "Razstava je na ogled od 1.7-31.8. v galeriji.",
            "Razstava je na ogled od prvega ¦ sedmega do enaintridesetega ¦ osmega v galeriji.",
        ),
        (
            Slovenian,
            "Razstava bo odprta od 5.10-12.10.2026 v galeriji.",
            "Razstava bo odprta od petega ¦ desetega do dvanajstega ¦ desetega ¦ dva tisoč šestindvajset v galeriji.",
        ),
        (Slovenian, "v členih 3.1. in 3.2. te pogodbe", "v členih tri·ena in tri·dve te pogodbe"),
        (Slovenian, "Različici 3.2. in 3.3. sta na voljo.", "Različici tri·dve in tri·tri sta na voljo."),
        (Slovenian, "Vabljeni 5.10. 18.00 v knjižnico!", "Vabljeni petega ¦ desetega osemnajst ¦ nič nič v knjižnico!"),
        (Slovenian, "Dodajte 1-1,5 kozarec vode.", "Dodajte en do ena cela pet kozarec vode."),
        (
            Slovenian,
            "Zmagali smo 3 : 1, 5. in 6. tekma sta v torek.",
            "Zmagali smo tri : ena, peta in šesta tekma sta v torek.",
        ),
        (Slovenian, "učenci 3, 4. in 5. razreda", "učenci tri, četrtega in petega razreda"),
        (Slovenian, "učenci 3., 4. in 5. razreda", "učenci tretjega, četrtega in petega razreda"),
        (Slovenian, "Od 5.10-12. 10. 2026", "Od petega ¦ desetega do dvanajstega ¦ desetega ¦ dva tisoč šestindvajset"),
        (
            Slovenian,
            "Od 7.30-12. in od 13.30-17.",
            "Od sedmih ¦ trideset do dvanajstih in od trinajstih ¦ trideset do sedemnajstih.",
        ),
        (Slovenian, "Krim - Olimpija 5.10. 28:25", "Krim - Olimpija petega ¦ desetega osemindvajset:petindvajset"),
        (Slovenian, "Oddaja Dnevnik 19.00–19.27", "Oddaja Dnevnik devetnajst ¦ nič nič do devetnajst ¦ sedemindvajset"),
        (
            Slovenian,
            "Popolna zapora ceste 9.07–9.42",
            "Popolna zapora ceste devet ¦ nič sedem do devet ¦ dvainštirideset",
        ),
        (Slovenian, "Mrk bo viden 18.33–20.17", "Mrk bo viden osemnajst ¦ triintrideset do dvajset ¦ sedemnajst"),
        (Slovenian, "95 % IZ 1.07–1.19", "petindevetdeset odstotkov IZ ena·nič sedem do ena·devetnajst"),
        (Slovenian, "razpon 6.12–8.48", "razpon šest·dvanajst do osem·oseminštirideset"),
        (Slovenian, "med 10:00-12:30 uro", "med deseto in dvanajsto uro in trideset minut"),
        (Slovenian, "med 8:00-10:00", "med osmo in deseto"),
        (
            Slovenian,
            "Razmerje glasov je 48 %-52 %",
            "Razmerje glasov je oseminštirideset odstotkov-dvainpetdeset odstotkov",
        ),
        (Slovenian, "Razmerje: 30 %-70 %", "Razmerje: trideset odstotkov-sedemdeset odstotkov"),
        (Slovenian, "Delitev stroškov 40 %-60 %", "Delitev stroškov štirideset odstotkov-šestdeset odstotkov"),
        (
            Slovenian,
            "Rezultat referenduma je bil 48 %-52 %",
            "Rezultat referenduma je bil oseminštirideset odstotkov-dvainpetdeset odstotkov",
        ),
        (Slovenian, "Vlažnost 10 %-90 %", "Vlažnost deset odstotkov do devetdeset odstotkov"),
        (Slovenian, "od 5.3-12.3. v galeriji", "od petega ¦ tretjega do dvanajstega ¦ tretjega v galeriji"),
        (Slovenian, "od 1.7–31.8. v galeriji", "od prvega ¦ sedmega do enaintridesetega ¦ osmega v galeriji"),
        (Slovenian, "od 1.5-2.5.", "od ena·pet do dve·pet."),
        (Slovenian, "od 5.10–12.10.2026", "od petega ¦ desetega do dvanajstega ¦ desetega ¦ dva tisoč šestindvajset"),
        (Slovenian, "v poglavjih 3.1 in 3.2.", "v poglavjih tri·ena in tri·dve."),
        (Slovenian, "v odstavkih 3.1. in 3.2.", "v odstavkih tri·ena in tri·dve."),
        (Slovenian, "s točkama 3.1. in 3.2.", "s točkama tri·ena in tri·dve."),
        (Slovenian, "iz točk 3.1. in 3.2.", "iz točk tri·ena in tri·dve."),
        (Slovenian, "iz členov 3.1. in 3.2.", "iz členov tri·ena in tri·dve."),
        (Slovenian, "Verziji 3.2. in 3.3. sta na voljo", "Verziji tri·dve in tri·tri sta na voljo"),
        (
            Slovenian,
            "Različice 3.1., 3.2. in 3.3. niso več podprte",
            "Različice tri·ena., tri·dve in tri·tri niso več podprte",
        ),
        (
            Slovenian,
            "Trgovina bo odprta 24.12. 8.00-13.00",
            "Trgovina bo odprta štiriindvajsetega ¦ dvanajstega osem ¦ nič nič do trinajst ¦ nič nič",
        ),
        (Slovenian, "Koncert bo 5.10. 20.00", "Koncert bo petega ¦ desetega dvajset ¦ nič nič"),
        (Slovenian, "1–1,5 liter", "en do ena cela pet liter"),
        (Slovenian, "1–1,5 žlic", "ena do ena cela pet žlic"),
        (Slovenian, "Stane 1–1,5 evro", "Stane en do ena cela pet evro"),
        (Slovenian, "Od 1.7. do 31.8. je zaprto.", "Od prvega ¦ sedmega do enaintridesetega ¦ osmega je zaprto."),
        (Slovenian, "1.7.-31.8.", "prvega ¦ sedmega do enaintridesetega ¦ osmega."),
        (Slovenian, "od 08.00-16.00", "od osmih do šestnajstih"),
    ]);
}

/// The maintainer's answer of 2026-12-25 to the question of ISSUES.md I-157: *Članak 5.*
/// is *peti* at the end of a sentence too, where it had been *pet*. The period stays,
/// unless what follows shows that it is the ordinal's alone.
#[test]
fn the_number_of_an_article_that_ends_a_sentence_is_an_ordinal() {
    assert_southern(&[
        ("Članak 5.", "Članak peti."),
        ("Članak 5.\nDefinicije", "Članak peti.\nDefinicije"),
        ("To je propisano u članku 5.", "To je propisano u članku petom."),
        ("Prema članku 12. Odluke se donose većinom.", "Prema članku dvanaestom. Odluke se donose većinom."),
        ("Nadležan je odbor iz članka 5. Ostale odluke", "Nadležan je odbor iz članka petog. Ostale odluke"),
        ("u skladu s člankom 5. stavkom 2.", "u skladu s člankom petim stavkom drugim."),
        ("Prelazimo na točku 4. Riječ ima", "Prelazimo na točku četvrtu. Riječ ima"),
        ("Točka 3. Prijedlog odluke", "Točka treća. Prijedlog odluke"),
        ("Vidi poglavlje 5.", "Vidi poglavlje peto."),
        ("Glava 3.", "Glava treća."),
        ("Vidi članke 5-7.", "Vidi članke peti do sedmi."),
        ("Vidi članke 8., 9. i 10.", "Vidi članke osmi, deveti i deseti."),
        ("Članak 5. 1. Poslodavac je dužan", "Članak peti. jedan. Poslodavac je dužan"),
        ("Članak 5. (1) Ovaj Zakon", "Članak peti. (jedan) Ovaj Zakon"),
        // The period is the ordinal's alone
        ("Radnik (članak 5.) ima pravo", "Radnik (članak peti) ima pravo"),
        ("Radnik ima pravo (članak 5.).", "Radnik ima pravo (članak peti)."),
        ("u članku 5.; ako nije", "u članku petom; ako nije"),
        ("(članci 5. i 6.) ne vrijede", "(članci peti i šesti) ne vrijede"),
        // Abbreviated
        ("Vidi čl. 5.", "Vidi čl. peti."),
        ("Prema čl. 5. st. 2.", "Prema čl. petom st. drugom."),
        ("Kazna je propisana (čl. 5.)", "Kazna je propisana (čl. peti.)"),
        ("na osnovu čl. 5. st. 2.", "na osnovu čl. petog st. drugog."),
        // A small letter behind a dash or a bracket: the sentence goes on
        ("Članak 10. – stavak 2. – točka a", "Članak deseti – stavak drugi – točka a"),
        ("iz članka 5. (u daljnjem tekstu: radnik) ima", "iz članka petog (u daljnjem tekstu: radnik) ima"),
        ("kršenje članka 6. (pravo na suđenje).", "kršenje članka šestog (pravo na suđenje)."),
        ("Prema članku 5.Zakona o radu", "Prema članku petom Zakona o radu"),
        ("iz članaka 5., 6. a i 7. ovog zakona", "iz članaka petog, šestog a i sedmog ovog zakona"),
        ("Prema stavku drugom članka 45.", "Prema stavku drugom članka četrdeset petog."),
        ("Vidi članke 5-7. i 9.", "Vidi članke peti do sedmi i deveti."),
        // How many there are, a year, a date, numbers without periods of their own
        ("Broj članova 5.", "Broj članova pet."),
        ("Ukupno točaka 12.", "Ukupno točaka dvanaest."),
        ("Broj poglavlja 5.", "Broj poglavlja pet."),
        ("Broj usvojenih amandmana 12.", "Broj usvojenih amandmana dvanaest."),
        ("Usvojeno amandmana 7.", "Usvojeno amandmana sedam."),
        ("Broj članova 5-7.", "Broj članova pet do sedam."),
        ("Prilozi 3.", "Prilozi tri."),
        ("Vidi članke 3, 5-7.", "Vidi članke tri, pet do sedam."),
        ("dati status člana20.", "dati status člana dvadeset."),
        ("Ulica kralja Petra br. 5, st. 3.", "Ulica kralja Petra broj pet, st. tri."),
        ("Vidi članke 5 i 6.", "Vidi članke pet i šest."),
        ("članak 5 stavak 2.", "članak pet stavak dva."),
        ("Vidi članak 5", "Vidi članak pet"),
        ("Vidi članak 5...", "Vidi članak pet..."),
        ("Vidi stranicu 5.", "Vidi stranicu pet."),
        ("Crtež SK.19-ST.35.", "Crtež SK.devetnaest-ST.trideset pet."),
    ]);
    assert_eq!(
        numbers(Croatian, "Objavio je članak 2019., a knjigu 2020."),
        "Objavio je članak dvije tisuće devetnaeste, a knjigu dvije tisuće dvadeset."
    );
    assert_eq!(numbers(Serbian, "Члан 5."), "Члан peti.");
    assert_eq!(numbers(Serbian, "Види тачку 3. Даље"), "Види тачку treću. Даље");
    assert_eq!(numbers(Serbian, "u stavu 2."), "u stavu drugom.");
}

/// The abbreviated label has the case that the word written out would have: the one of
/// the label before it, else what the word before them asks for (I-170).
#[test]
fn an_abbreviated_label_has_the_case_of_the_word_written_out() {
    assert_southern(&[
        ("Povreda iz članka 5. st. 2.", "Povreda iz članka petog st. drugog."),
        ("S člankom 6., st. 1.", "S člankom šestim, st. prvim."),
        ("Prema čl. 5., st. 2., toč. 3.", "Prema čl. petom, st. drugom, toč. trećoj."),
        ("Prema st. 2. čl. 5.", "Prema st. drugom čl. petog."),
        ("Kršenje čl. 5. i čl. 6.", "Kršenje čl. petog i čl. šestog."),
        ("U čl. 5. st. 2. i čl. 6. st. 1.", "U čl. petom st. drugom i čl. šestom st. prvom."),
        ("Vidi čl. 5. st. 2. toč. 3.", "Vidi čl. peti st. drugi toč. treću."),
        ("Vidjeti toč. 3.", "Vidjeti toč. treću."),
        ("Briše se toč. 2.", "Briše se toč. druga."),
        ("Prekršio je toč. 2.", "Prekršio je toč. drugu."),
        ("Tako glasi toč. 5.", "Tako glasi toč. peta."),
        ("(posebno čl. 34.)", "(posebno čl. trideset četvrti.)"),
        // Measured on the words written out
        ("Poziva se na čl. 6.", "Poziva se na čl. šesti."),
        ("S obzirom na toč. 5.", "S obzirom na toč. petu."),
        ("Presuda se temelji na čl. 5.", "Presuda se temelji na čl. petom."),
        ("Kazna je propisana čl. 18. Zakona o radu", "Kazna je propisana čl. osamnaestim Zakona o radu"),
        ("Upisano pod toč. 1.", "Upisano pod toč. prvom."),
        ("Glasujemo za toč. 5.", "Glasujemo za toč. petu."),
        ("Predmet je vezan uz čl. 6.", "Predmet je vezan uz čl. šesti."),
        // In the middle of a sentence too, where the word behind had given the ending
        ("Prema čl. 5. radnik ima pravo", "Prema čl. petom radnik ima pravo"),
        ("u st. 3. riječi se zamjenjuju", "u st. trećem riječi se zamjenjuju"),
        ("Dosadašnji čl. 5. postaje čl. 6.", "Dosadašnji čl. peti postaje čl. šesti."),
    ]);
    assert_eq!(numbers(Serbian, "На основу члана 6. ст. 1."), "На основу члана šestog ст. prvog.");
    assert_eq!(numbers(Serbian, "Члан 5. 1. Послодавац је дужан"), "Члан peti. jedan. Послодавац је дужан");
}

/// The same in a list of citations with the names of laws between them, and behind the
/// kinds of words a law or a judgment has there (I-170).
#[test]
fn an_abbreviated_label_in_a_list_and_behind_every_kind_of_word() {
    assert_southern(&[
        // Each article has the case of the list
        (
            "Na temelju čl. 35. Zakona o upravi (NN 33/01, 60/01) i čl. 20. Statuta",
            "Na temelju čl. trideset petog Zakona o upravi (NN trideset tri/nula jedan, šezdeset/nula jedan) i čl. \
             dvadesetog Statuta",
        ),
        (
            "Primjenom čl. 4. Zakona, čl. 9. Statuta i čl. 7. Pravilnika",
            "Primjenom čl. četvrtog Zakona, čl. devetog Statuta i čl. sedmog Pravilnika",
        ),
        ("Prema čl. 5. ZOR-a i čl. 6. Pravilnika", "Prema čl. petom ZOR-a i čl. šestom Pravilnika"),
        (
            "Prema čl. 15. st. 1., čl. 16. i čl. 17. Zakona",
            "Prema čl. petnaestom st. prvom, čl. šesnaestom i čl. sedamnaestom Zakona",
        ),
        ("Vidi čl. 5. st. 1., čl. 6. i čl. 7.", "Vidi čl. peti st. prvi, čl. šesti i čl. sedmi."),
        ("Obveza iz čl. 5., kao i čl. 7. Zakona", "Obveza iz čl. petog, kao i čl. sedmog Zakona"),
        ("na osnovu čl. 5, 6. i 7. Zakona", "na osnovu čl. petog, šestog i sedmog Zakona"),
        (
            "primjena članaka od 9. do 12. i čl. 15. Zakona",
            "primjena članaka od devetog do dvanaestog i čl. petnaestog Zakona",
        ),
        ("Iz toč. a) st. 2. ovog članka", "Iz toč. a) st. drugog ovog članka"),
        ("Iz toč. II. st. 3. ove presude", "Iz toč. druge st. trećeg ove presude"),
        // The paragraph that is amended is the subject
        ("U čl. 5. st. 2. mijenja se i glasi:", "U čl. petom st. drugi mijenja se i glasi:"),
        ("U čl. 12. st. 3. postaje st. 4.", "U čl. dvanaestom st. treći postaje st. četvrti."),
        ("U čl. 5. st. 2. riječi se brišu.", "U čl. petom st. drugom riječi se brišu."),
        // Nouns that look like an adjective, a verb or a command
        ("U skladu s odredbom čl. 8. Zakona", "U skladu s odredbom čl. osmog Zakona"),
        ("Odluka o izmjeni i dopuni čl. 8. Statuta", "Odluka o izmjeni i dopuni čl. osmog Statuta"),
        ("Povreda načela čl. 6. Konvencije", "Povreda načela čl. šestog Konvencije"),
        ("Definiranje čl. 5. Zakona", "Definiranje čl. petog Zakona"),
        ("IZJAVA IZ ČL. 18. ZAKONA", "IZJAVA IZ ČL. osamnaestog ZAKONA"),
        // Verbs, participles and adjectives before the label
        ("Sud je utvrdio da nije povrijeđen čl. 6.", "Sud je utvrdio da nije povrijeđen čl. šesti."),
        ("Usvojena je toč. 3.", "Usvojena je toč. treća."),
        ("Osporeni čl. 8. primjenjuje se", "Osporeni čl. osmi primjenjuje se"),
        ("Tužitelj osporava čl. 8.", "Tužitelj osporava čl. osmi."),
        ("Primjenjujući čl. 8., sud je odbio zahtjev", "Primjenjujući čl. osmi, sud je odbio zahtjev"),
        ("Ne dovodeći u pitanje čl. 5., radnik", "Ne dovodeći u pitanje čl. peti, radnik"),
        ("Tužitelj temelji svoj zahtjev na čl. 15. Zakona", "Tužitelj temelji svoj zahtjev na čl. petnaestom Zakona"),
        ("dužan je pridržavati se čl. 5. Zakona", "dužan je pridržavati se čl. petog Zakona"),
        ("Primjenjuje se čl. 14., a ne čl. 20.", "Primjenjuje se čl. četrnaesti, a ne čl. dvadeseti."),
        // A flat
        ("Ulica 5, III. kat, st. 12.", "Ulica pet, treći kat, st. dvanaest."),
        ("sprat II, st. 12.", "sprat dva, st. dvanaest."),
    ]);
    assert_eq!(numbers(Serbian, "ИЗЈАВА ИЗ ЧЛ. 75. ЗАКОНА"), "ИЗЈАВА ИЗ ЧЛ. sedamdeset petog ЗАКОНА");
    assert_eq!(
        numbers(Croatian, "Na temelju članka 5. Zakona o radu, stavka 2."),
        "Na temelju članka petog Zakona o radu, stavka drugog."
    );
}

/// The laws, the clauses and the nouns that had misled the rule: a list whose first law
/// has no article, a verb far from its "na", a flat, the paragraph's article, a law by its
/// initials (I-170).
#[test]
fn an_abbreviated_label_among_laws_clauses_and_addresses() {
    assert_southern(&[
        (
            "Na temelju Zakona o proračunu (NN 144/21) i čl. 32. Statuta",
            "Na temelju Zakona o proračunu (NN sto četrdeset četiri/dvadeset jedan) i čl. trideset drugog Statuta",
        ),
        (
            "Prema Zakonu o radu (NN 93/14) i čl. 5. Pravilnika",
            "Prema Zakonu o radu (NN devedeset tri/četrnaest) i čl. petom Pravilnika",
        ),
        (
            "Na temelju čl. 54. Zakona (NN 76/93; 29/97) i čl. 58. Statuta",
            "Na temelju čl. pedeset četvrtog Zakona (NN sedamdeset šest/devedeset tri; dvadeset devet/devedeset sedam) i čl. pedeset osmog Statuta",
        ),
        (
            "Odluka o kamatama temelji se na čl. 29. Zakona, a odluka o trošku na čl. 15. Zakona",
            "Odluka o kamatama temelji se na čl. dvadeset devetom Zakona, a odluka o trošku na čl. petnaestom Zakona",
        ),
        ("Na čl. 5. Zakona temelji se zahtjev", "Na čl. petom Zakona temelji se zahtjev"),
        ("Tužitelj se osnovano poziva na čl. 15. Zakona", "Tužitelj se osnovano poziva na čl. petnaesti Zakona"),
        ("Do stupanja na snagu čl. 5. ovoga Zakona", "Do stupanja na snagu čl. petog ovoga Zakona"),
        ("Stupa na snagu čl. 5.", "Stupa na snagu čl. peti."),
        ("Nisu ispunjeni uvjeti čl. 8. st. 2. Konvencije", "Nisu ispunjeni uvjeti čl. osmog st. drugog Konvencije"),
        ("Predmet čl. 8. Ugovora", "Predmet čl. osmog Ugovora"),
        (
            "Radi se o bitnoj povredi čl. 37. st. 1. Zakona",
            "Radi se o bitnoj povredi čl. trideset sedmog st. prvog Zakona",
        ),
        ("na temelju čl. 28. st. IV. prijedloga", "na temelju čl. dvadeset osmog st. četvrtog prijedloga"),
        ("Povreda čl. VI st. 3. tač. b) Ustava", "Povreda čl. šestog st. trećeg tač. b) Ustava"),
        ("Iz članka 5.a st. 2. Zakona", "Iz članka petog a st. drugog Zakona"),
        (
            "Predmet iz čl. 1. je stan, Ulica 4, sprat 3, st. 5.",
            "Predmet iz čl. prvog je stan, Ulica četiri, sprat tri, st. pet.",
        ),
        ("U Pravilniku o radu čl. 5. mijenja se i glasi:", "U Pravilniku o radu čl. peti mijenja se i glasi:"),
        ("Stav 2. čl. 5. briše se.", "Stav drugi čl. petog briše se."),
        ("Povrijeđen je i čl. 13.", "Povrijeđen je i čl. trinaesti."),
        (
            "Tako je propisano u čl. 5. Međutim, čl. 6. to mijenja",
            "Tako je propisano u čl. petom. Međutim, čl. šesti to mijenja",
        ),
        ("Rok iz čl. 5. je kratak, a čl. 6. to mijenja", "Rok iz čl. petog je kratak, a čl. šesti to mijenja"),
        ("Jednoglasno se usvaja toč. 3.", "Jednoglasno se usvaja toč. treća."),
        ("Stavljam na glasanje toč. 3.", "Stavljam na glasanje toč. treću."),
        ("Čl. 8. Zakona propisano je da", "Čl. osmim Zakona propisano je da"),
        ("Povreda Čl. 5. ovog Ugovora", "Povreda Čl. petog ovog Ugovora"),
        ("Prema toč. 4.3. ovog Ugovora", "Prema toč. četiri\u{2024}tri ovog Ugovora"),
        ("Iz čl. 28. st. 1. KZ/11 na štetu", "Iz čl. dvadeset osmog st. prvog KZ/jedanaest na štetu"),
        ("Na osnovu čl. 39. ZPP odlučio je", "Na osnovu čl. trideset devetog ZPP odlučio je"),
        ("Prema čl. 5. ZOR propisuje", "Prema čl. petom. ZOR propisuje"),
        ("Prema Tbr. 7. toč. 1. Tarife", "Prema Tbr. sedmom toč. prvoj Tarife"),
        (
            "Na temelju članka 35. Zakona, članka 12. Odluke o redu",
            "Na temelju članka trideset petog Zakona, članka dvanaestog Odluke o redu",
        ),
        ("NA TEMELJU ČL. 5. I 6. ZAKONA", "NA TEMELJU ČL. petog I šestog ZAKONA"),
    ]);
}

/// Stavka is an item in Croatian too, where its genitive and dative are also those of
/// stavak, a paragraph (I-170).
#[test]
fn the_number_of_an_item_that_ends_a_sentence() {
    assert_southern(&[
        ("Račun, stavka 5.", "Račun, stavka peta."),
        ("Briše se stavka 5.", "Briše se stavka peta."),
        ("Vidi stavku 3.", "Vidi stavku treću."),
        ("Osporavam stavku 3.", "Osporavam stavku treću."),
        ("iz članka 20., stavka 1.", "iz članka dvadesetog, stavka prvog."),
        ("iz članka 5. stavka 2.", "iz članka petog stavka drugog."),
        ("u članku 5. stavku 2.", "u članku petom stavku drugom."),
    ]);
    assert_eq!(
        numbers(Croatian, "Preraspodjela za proračunsku stavku 1004."),
        "Preraspodjela za proračunsku stavku tisuću četvrtu."
    );
    assert_eq!(numbers(Croatian, "iz točke (b) stavka 1."), "iz točke (b) stavka prvog.");
    assert_eq!(numbers(Croatian, "u točki (b) stavku 1."), "u točki (b) stavku prvom.");
    assert_eq!(numbers(Croatian, "sukladno stavku 1."), "sukladno stavku prvom.");
}

/// The review of 2026-12-26 (ISSUES.md I-173 to I-176): the name of the decimal point is no
/// numbered item, s 1 stavkom counts, and a preposition governs what a conjunction joins.
#[test]
fn a_number_agrees_across_a_conjunction() {
    assert_southern(&[
        ("Verzija 8 točka 1.", "Verzija osam točka jedan."),
        ("Temperatura je 36 točka 6.", "Temperatura je trideset šest točka šest."),
        ("Temperatura je 36 tačka 6.", "Temperatura je trideset šest tačka šest."),
        ("Vidi točku 6.", "Vidi točku šestu."),
        ("popis s 1 stavkom", "popis s jednom stavkom"),
        ("tablica s 1 retkom i 1 stupcem", "tablica s jednim retkom i jednim stupcem"),
        ("tablica sa 1 kolonom i 1 redom", "tablica sa jednom kolonom i jednim redom"),
        ("s 2 retka i 3 stupca", "s dva retka i tri stupca"),
        ("Imate 2 obavijesti", "Imate dvije obavijesti"),
        ("2 mogućnosti", "dvije mogućnosti"),
        ("od 5. obavijesti", "od pete obavijesti"),
        // A verb, no noun in -ti
        ("Osoba 2 koristi uređaj", "Osoba dva koristi uređaj"),
    ]);
    assert_slovenian(&[
        ("Temperatura je 36 pika 6.", "Temperatura je šestintrideset pika šest."),
        ("z 2 vrsticama in 3 stolpci", "z dvema vrsticama in tremi stolpci"),
        ("z 1 vrstico in 1 stolpcem", "z eno vrstico in enim stolpcem"),
        ("tabela z 1 stolpcem in 1 vrstico", "tabela z enim stolpcem in eno vrstico"),
        ("s 3 sobami in 4 kopalnicami", "s tremi sobami in štirimi kopalnicami"),
        // A phrase of its own behind the conjunction
        ("Zmešajte z 10 ml vode in 2 minuti mešajte", "Zmešajte z deset ml vode in dve minuti mešajte"),
    ]);
}

/// One in the genitive (I-177): Instaliranje 1 dodatka; the nouns that have no singular and
/// the nominative of jedna minuta stay.
#[test]
fn one_agrees_with_a_genitive_that_no_preposition_shows() {
    assert_southern(&[
        ("Instaliranje 1 dodatka", "Instaliranje jednog dodatka"),
        ("Cijena 1 sata", "Cijena jednog sata"),
        ("Imam 1 psa", "Imam jednog psa"),
        ("Brisanje 1 elementa", "Brisanje jednog elementa"),
        ("Preuzimanje 1 ažuriranja", "Preuzimanje jednog ažuriranja"),
        ("Naziv 1 programa", "Naziv jednog programa"),
        ("21 programa", "dvadeset jedan programa"),
        ("2 u 1 proizvoda", "dva u jedan proizvoda"),
        ("1 kolega", "jedan kolega"),
        ("1 minuta", "jedna minuta"),
        ("1 škola", "jedna škola"),
        ("1-10 pitanja", "jedno do deset pitanja"),
    ]);
    assert_eq!(numbers(Croatian, "u iznosu 1 eura"), "u iznosu jednog eura");
    assert_eq!(numbers(Serbian, "u iznosu 1 evra"), "u iznosu jednog evra");
    assert_slovenian(&[
        ("cena 1 ure", "cena ene ure"),
        ("Cena 1 minute je visoka.", "Cena ene minute je visoka."),
        ("1 polje", "eno polje"),
        ("1 rdeče jabolko", "eno rdeče jabolko"),
        ("Imam 1 dekle.", "Imam eno dekle."),
        ("Pritisnite Ctrl+1 prikličite", "Pritisnite Ctrl+ena prikličite"),
    ]);
}

/// A hexadecimal number is read digit by digit (I-179): 0x80070005 was *nula puta* and
/// eighty million.
#[test]
fn a_hexadecimal_number_is_read_digit_by_digit() {
    assert_southern(&[
        ("Greška 0x80070005", &format!("Greška nula X{CODE} osam nula nula sedam nula nula nula pet")),
        ("0x1F", &format!("nula X{CODE} jedan F{CODE}")),
        ("4x4 i 2x", "četiri puta četiri i dva puta"),
    ]);
    assert_slovenian(&[("Napaka 0x80070005", &format!("Napaka nič X{CODE} osem nič nič sedem nič nič nič pet"))]);
    let read = digits(Croatian, "Greška 0x80070005");
    assert_eq!(read, format!("Greška nula X{CODE} osam nula nula sedam nula nula nula pet"));
}

/// The s behind a number is the preposition where the instrumental follows it (I-180).
#[test]
fn an_s_before_the_instrumental_is_no_second() {
    assert_southern(&[
        ("Soba za 2 s doručkom", "Soba za dva s doručkom"),
        ("Pobijedili su 2:1 s 10 igrača", "Pobijedili su dva:jedan s deset igrača"),
        ("traje 2 s", "traje dvije s"),
        ("2 s prije kraja", "dvije s prije kraja"),
    ]);
    assert_slovenian(&[
        ("Soba za 2 s zajtrkom", "Soba za dva s zajtrkom"),
        ("Sobi: 2 s pogledom na morje", "Sobi: dve s pogledom na morje"),
        ("traja 2 s", "traja dve s"),
    ]);
}

/// An ordinal before a verb in the first person (I-181) and before a preposition and another
/// ordinal (I-182).
#[test]
fn an_ordinal_before_a_first_person_and_before_another_ordinal() {
    assert_southern(&[
        ("Od 1. radim od kuće", "Od prvog radim od kuće"),
        ("Do 15. platim", "Do petnaestog platim"),
        ("u noći s 24. na 25. prosinca", "u noći s dvadeset četvrtog na dvadeset petog prosinca"),
        ("iz 2. u 3. razred", "iz drugog u treći razred"),
        ("s 1. na 2. kat", "s prvog na drugi kat"),
        ("s 88. na 93. mjestu", "s osamdeset osmog na devedeset trećem mjestu"),
    ]);
    assert_slovenian(&[
        ("Od 1. delam od doma.", "Od prvega delam od doma."),
        ("V petek 5. grem domov.", "V petek petega grem domov."),
        ("Ob 6. končam.", "Ob šesti končam."),
        ("1. demo igre", "prvo demo igre"),
        ("2. najem stanovanja", "drugi najem stanovanja"),
        ("s 24. na 25. december", "s štiriindvajsetega na petindvajseti december"),
        ("iz 2. v 3. razred", "iz drugega v tretji razred"),
        ("iz 4. v 5. klopi", "iz četrte v peti klopi"),
    ]);
}

/// A number before a unit is in the case of its preposition, the sign's noun with it (I-183),
/// and an ordinal before min has its gender (I-185).
#[test]
fn one_before_a_unit_is_in_the_case_of_the_preposition() {
    assert_southern(&[
        ("popust od 1 €", "popust od jednog eura"),
        ("do 21 €", "do dvadeset jednog eura"),
        ("do 1 h", "do jedan h"),
    ]);
    for language in [Croatian, Bosnian] {
        assert_eq!(numbers(language, "za 1 min"), "za jednu min");
        assert_eq!(numbers(language, "prije 1 min"), "prije jedne min");
        assert_eq!(numbers(language, "u 1 min"), "u jednoj min");
        assert_eq!(numbers(language, "1 min"), "jedna min");
        assert_eq!(numbers(language, "2 min"), "dvije min");
    }
    // Serbian minut is masculine (I-213)
    assert_eq!(numbers(Serbian, "za 1 min"), "za jedan min");
    assert_eq!(numbers(Serbian, "pre 1 min"), "pre jednog min");
    assert_eq!(numbers(Serbian, "u 1 min"), "u jednom min");
    assert_eq!(numbers(Serbian, "1 min"), "jedan min");
    assert_eq!(numbers(Serbian, "2 min"), "dva min");
    assert_eq!(numbers(Serbian, "od 1 do 2 min"), "od jednog do dva min");
    for (language, fifth, until) in [
        (Croatian, "u petoj min", "do devedesete min"),
        (Serbian, "u petom min", "do devedesetog min"),
        (Bosnian, "u petoj min", "do devedesete min"),
    ] {
        assert_eq!(numbers(language, "u 5. min"), fifth);
        assert_eq!(numbers(language, "do 90. min"), until);
    }
    assert_slovenian(&[
        ("traja 1 min", "traja ena min"),
        ("od 1 min", "od ene min"),
        ("za 1 min", "za eno min"),
        ("do 2 kg", "do dveh kg"),
        ("z 2 GB", "z dvema GB"),
        ("nad 2 kg", "nad dva kg"),
        // From 3 on the plain form
        ("do 5 kg", "do pet kg"),
        ("od 2 do 5 kg", "od dva do pet kg"),
        ("od 1 do 2 kg", "od enega do dveh kg"),
        ("z 1 do 2 GB", "z enim do dvema GB"),
        // The hour, not the preposition h
        ("Status 8 h 30 min", "Status osem h trideset min"),
    ]);
}

/// 3. po veličini grad, 2. po redu (I-184).
#[test]
fn an_ordinal_that_ranks_is_an_ordinal() {
    assert_southern(&[
        ("3. po veličini grad", "treći po veličini grad"),
        ("Ona je 2. po redu", "Ona je druga po redu"),
        ("Marko je bio 3. po redu", "Marko je bio treći po redu"),
        ("Marko je 3. po redu", "Marko je treći po redu"),
        ("Mjesto je 3. po veličini", "Mjesto je treće po veličini"),
        ("u 12. po veličini nacionalnu ligu", "u dvanaestu po veličini nacionalnu ligu"),
    ]);
    assert_slovenian(&[
        ("2. po vrsti", "drugi po vrsti"),
        ("Marko je bil 3. po vrsti", "Marko je bil tretji po vrsti"),
        ("Marko je 3. po vrsti", "Marko je tretji po vrsti"),
        ("Mesto je 3. po velikosti", "Mesto je tretje po velikosti"),
        ("3. po velikosti mesto", "tretje po velikosti mesto"),
    ]);
}

/// The masculine nouns in -a and the lime tree (I-186), and the endings written on to a
/// number (I-187).
#[test]
fn masculine_nouns_in_a_and_endings_written_on_to_a_number() {
    assert_southern(&[
        ("2 kolege", "dva kolege"),
        ("51 lipa", "pedeset jedna lipa"),
        ("2 lipe", "dvije lipe"),
        ("1 oko", "jedno oko"),
        ("10-ak minuta", "desetak minuta"),
        ("90-ih godina", "devedesetih godina"),
        ("5-ero djece", "petero djece"),
        ("100-tinjak", "stotinjak"),
        ("20-tak", "dvadesetak"),
        ("2-oje", "dvoje"),
        ("2-godišnji", "dvogodišnji"),
    ]);
    assert_slovenian(&[
        ("90-ih let", "devetdesetih let"),
        ("v 60-tih", "v šestdesetih"),
        ("20-ega maja", "dvajsetega maja"),
        ("ob 4-ih", "ob štirih"),
        ("s 4-imi zaklopkami", "s štirimi zaklopkami"),
        ("v 3-eh dneh", "v treh dneh"),
        ("pred 7-mi minutami", "pred sedmimi minutami"),
        ("7-mi dan", "sedmi dan"),
        ("2-krat", "dvakrat"),
        ("3-letna", "triletna"),
    ]);
}

/// A result is no range (I-188), and two numbers of three digits are one where they rise and
/// a unit or a counted noun follows (I-189).
#[test]
fn results_and_ranges_of_three_digits() {
    assert_southern(&[
        ("Hajduk je pobijedio 3–1.", "Hajduk je pobijedio tri – jedan."),
        ("2–3 dana", "dva do tri dana"),
        ("200-250 ml vode", "dvjesto do dvjesto pedeset ml vode"),
        ("120-130 km/h", "sto dvadeset do sto trideset km/h"),
        ("716-844", "sedamsto šesnaest-osamsto četrdeset četiri"),
        ("250-200 ml", "dvjesto pedeset-dvjesto ml"),
    ]);
    assert_slovenian(&[
        ("Zmagali so 3–1.", "Zmagali so tri – ena."),
        ("od 10–5", "od deset do pet"),
        ("200-250 ml vode", "dvesto do dvesto petdeset ml vode"),
        ("150-200 ljudi", "sto petdeset do dvesto ljudi"),
        ("716-844", "sedemsto šestnajst-osemsto štiriinštirideset"),
    ]);
}

/// A range that begins with 1 is in the accusative where a verb asks for it
/// (the maintainer's remarks on I-125 and I-140, 26 December 2026): its object,
/// how long something lasts, and people and animals in the genitive's form. The
/// subject stays in the nominative, also with "se".
#[test]
fn a_range_from_one_has_the_case_its_verb_asks_for() {
    assert_southern(&[
        ("Igra ima 1-6 igrača.", "Igra ima jednog do šest igrača."),
        ("Igra za 1-6 igrača.", "Igra za jednog do šest igrača."),
        ("Soba prima 1-3 gosta.", "Soba prima jednog do tri gosta."),
        ("Imam 1-3 kolege.", "Imam jednog do tri kolege."),
        ("Dolazi 1-3 kolege.", "Dolazi jedan do tri kolege."),
        ("Tablica ima 1-5 stupaca.", "Tablica ima jedan do pet stupaca."),
        ("Tablica ima 1-2 mjesta.", "Tablica ima jedno do dva mjesta."),
        ("Traje 1-2 godine.", "Traje jednu do dvije godine."),
        ("Traje 1–2 godine.", "Traje jednu do dvije godine."),
        ("Trajala je 1-2 godine.", "Trajala je jednu do dvije godine."),
        ("Traje obično 1-2 godine.", "Traje obično jednu do dvije godine."),
        ("Dijete ima 1-2 godine.", "Dijete ima jednu do dvije godine."),
        ("Popij 1-2 tablete.", "Popij jednu do dvije tablete."),
        ("Uzimati 1-2 tablete dnevno.", "Uzimati jednu do dvije tablete dnevno."),
        ("Kupio sam 1-5 knjiga.", "Kupio sam jednu do pet knjiga."),
        ("Pripremi 1-2 šalice.", "Pripremi jednu do dvije šalice."),
        // the subject
        ("Uzima se 1-2 tablete.", "Uzima se jedna do dvije tablete."),
        ("Dnevno se uzima 1-2 tablete.", "Dnevno se uzima jedna do dvije tablete."),
        ("Treba 1-2 godine.", "Treba jedna do dvije godine."),
        ("Potrebna je 1-2 godine.", "Potrebna je jedna do dvije godine."),
        ("Dolazi 1-2 osobe.", "Dolazi jedna do dvije osobe."),
        ("U sobi ima 1-2 osobe.", "U sobi ima jedna do dvije osobe."),
        ("Ima 1-2 greške.", "Ima jedna do dvije greške."),
        ("1-2 osobe čekaju", "jedna do dvije osobe čekaju"),
        ("Još 1-2 kampanje.", "Još jedna do dvije kampanje."),
        // the same range written with words
        ("Traje 1 do 2 godine.", "Traje jednu do dvije godine."),
        ("Uzmi 1 ili 2 tablete.", "Uzmi jednu ili dvije tablete."),
        ("Za 1 ili 2 osobe.", "Za jednu ili dvije osobe."),
        ("S 1 ili 2 osobe.", "S jednom ili dvije osobe."),
        ("S 1-2 osobe.", "S jednom do dvije osobe."),
        ("S 1-2 gosta.", "S jednim do dva gosta."),
        ("Od 1 do 5 godina.", "Od jedne do pet godina."),
        ("Između 1 i 2 godine.", "Između jedne i dvije godine."),
        ("Radi od 1 do 3 sata.", "Radi od jedan do tri sata."),
        ("Ocjena od 1 do 5.", "Ocjena od jedan do pet."),
        ("Poglavlje 1 do 3 knjige.", "Poglavlje jedan do tri knjige."),
        ("Uzeti 1-2 dnevno.", "Uzeti jedan do dva dnevno."),
        // units
        ("Košta 1 kn.", "Košta jednu kn."),
        ("Dodaj 1 kg.", "Dodaj jedan kg."),
    ]);
    // (minuta is masculine in Serbian)
    for language in [Language::Croatian, Language::Bosnian] {
        assert_eq!(numbers(language, "Traje 1-2 min."), "Traje jednu do dvije min.");
        assert_eq!(numbers(language, "Pričekajte 1-5 minuta."), "Pričekajte jednu do pet minuta.");
        assert_eq!(numbers(language, "Ostala je 1 min."), "Ostala je jedna min.");
    }
    assert_eq!(numbers(Language::Serbian, "Лечење траје 1-2 године."), "Лечење траје jednu do dve године.");
    assert_eq!(numbers(Language::Serbian, "Sačekajte 1-5 minuta."), "Sačekajte jedan do pet minuta.");
}

/// The fifteenth review of 2026-12-27: a bullet, an arrow or a sign before a number is no
/// letter (I-204), and the 1 of 3x1 counts (I-208).
#[test]
fn a_sign_before_a_number_is_no_letter() {
    assert_southern(&[
        ("•1. mjesto", "• prvo mjesto"),
        ("→1. nagrada", "→ prva nagrada"),
        ("• 1. glava", "• prva glava"),
        ("— 7. listopada", "— sedmog listopada"),
        (
            "(5. svibnja 1920.—7. listopada 1990.)",
            "(petog svibnja tisuću devetsto dvadesete.— sedmog listopada tisuću devetsto devedesete.)",
        ),
        ("≈1 godina", "≈ jedna godina"),
        ("≥21 godina", "≥ dvadeset jedna godina"),
        ("3x1 tableta dnevno", "tri puta jedna tableta dnevno"),
        ("3×1 tableta dnevno", "tri puta jedna tableta dnevno"),
        // Written on to a name or to a longer number
        ("MPEG\u{2011}4. datoteka", "MPEG\u{2011} četiri. datoteka"),
        ("MPEG\u{2013}4. datoteka", "MPEG\u{2013} četiri. datoteka"),
        ("001 obrtnička komora", "nula nula jedna obrtnička komora"),
    ]);
    for (language, two) in [(Croatian, "dvije"), (Serbian, "dve"), (Bosnian, "dvije"), (Slovenian, "dve")] {
        assert_eq!(numbers(language, "≥2 ure").replace("  ", " "), format!("≥ {two} ure"));
        assert_eq!(numbers(language, "1x2 tablete").rsplit(' ').nth(1), Some(two), "{language:?}");
        assert_eq!(numbers(language, "A\u{2013}2 liga").replace("  ", " "), "A\u{2013} dva liga");
        // The telephone number has its groups behind the sign as behind a blank
        let glued = numbers(language, "☎091 234 5678").replace("  ", " ");
        assert_eq!(glued, numbers(language, "☎ 091 234 5678"), "{language:?}");
        assert_eq!(glued.matches(',').count(), 2, "{glued}");
    }
    assert_slovenian(&[
        ("•1. mesto", "• prvo mesto"),
        ("• 1. glava", "• prva glava"),
        ("Slika 02.jpg", "Slika nič dve.jpg"),
    ]);
}

/// Digit by digit the letters behind a number are no part of the last digit's name (I-205).
#[test]
fn digits_are_set_off_from_the_letters_behind_them() {
    for (text, words) in [
        ("5kg", "pet kg"),
        ("25a", "dva pet a"),
        ("15min", "jedan pet min"),
        ("5 kg", "pet kg"),
        ("MP3.", "MP tri."),
        ("5, a", "pet, a"),
        ("5°", "pet°"),
    ] {
        for language in SOUTHERN {
            let read = digits(language, text).replace(LETTER_CODE_MARK, "");
            assert_eq!(read, words, "{language:?} {text}");
        }
    }
    assert_eq!(digits(Slovenian, "15min"), "ena pet min");
    assert!(digits(Croatian, "u 20:03h").ends_with(" h"));
}

/// Behind 21, 31 a noun in -a is in the nominative or the genitive plural: only a
/// feminine one has jedna (I-206), and a genitive plural in -i is no dative (I-207).
#[test]
fn a_noun_behind_21_has_its_gender() {
    assert_southern(&[
        ("21 učenika", "dvadeset jedan učenika"),
        ("31 vojnika", "trideset jedan vojnika"),
        ("121 kilometara", "sto dvadeset jedan kilometara"),
        ("71 ispitanika", "sedamdeset jedan ispitanika"),
        ("21 tjedana", "dvadeset jedan tjedana"),
        ("21 mjesta", "dvadeset jedan mjesta"),
        ("od 2 osobe i 21 učenika", "od dvije osobe i dvadeset jednog učenika"),
        ("od 21 učenika", "od dvadeset jednog učenika"),
        ("21 kuća", "dvadeset jedna kuća"),
        ("21 djevojka", "dvadeset jedna djevojka"),
        ("21 karta", "dvadeset jedna karta"),
        ("21 knjiga", "dvadeset jedna knjiga"),
        ("21 komponenta", "dvadeset jedna komponenta"),
        ("21 aplikacija", "dvadeset jedna aplikacija"),
        ("21 nova poruka", "dvadeset jedna nova poruka"),
        ("21 nepročitana poruka", "dvadeset jedna nepročitana poruka"),
        ("1 lopta", "jedna lopta"),
        ("Traje 21 sekundi", "Traje dvadeset jedna sekundi"),
        ("31 milijardi", "trideset jedna milijardi"),
        ("21 torbi", "dvadeset jedna torbi"),
        ("od 21 sekundi", "od dvadeset jedne sekundi"),
        ("za 21 sekundi", "za dvadeset jednu sekundi"),
        ("u 21 sekundi", "u dvadeset jednoj sekundi"),
        ("prema 1 sekundi", "prema jednoj sekundi"),
    ]);
}

/// A unit written on to the number is counted as one behind a blank (I-209).
#[test]
fn a_unit_written_on_to_its_number_agrees() {
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        for (glued, apart) in [
            ("2min", "2 min"),
            ("1min", "1 min"),
            ("za 1min", "za 1 min"),
            ("od 1kg", "od 1 kg"),
            ("2s", "2 s"),
            ("22kg", "22 kg"),
            ("1-2min", "1-2 min"),
        ] {
            assert_eq!(numbers(language, glued).replace("  ", " "), numbers(language, apart), "{language:?} {glued}");
        }
        // The letter of a name, of a class
        for name in ["iPhone 2s", "iPhone 2S", "razred 2a"] {
            assert!(numbers(language, name).contains(" dva "), "{language:?} {name}");
        }
    }
    assert_eq!(numbers(Croatian, "2min").replace("  ", " "), "dvije min");
    assert_eq!(numbers(Croatian, "2kn").replace("  ", " "), "dvije kn");
    assert_slovenian(&[("2min", "dve min"), ("za 1min", "za eno min"), ("2kg", "dva kg")]);
}

/// The number before a half has the gender of the noun behind it (I-210).
#[test]
fn a_number_and_a_half_agrees_with_the_noun() {
    assert_southern(&[
        ("2 i pol godine", "dvije i pol godine"),
        ("2 i po godine", "dvije i po godine"),
        ("2 i pol milijarde", "dvije i pol milijarde"),
        ("22 i pol tone", "dvadeset dvije i pol tone"),
        ("1 i pol godinu", "jednu i pol godinu"),
        ("od 1 i pol godine", "od jedne i pol godine"),
        ("1 i pol tableta", "jedna i pol tableta"),
        ("2 i pol sata", "dva i pol sata"),
        ("1 i pol sata", "jedan i pol sata"),
        ("1 i pol metar", "jedan i pol metar"),
        ("2 i pol metra", "dva i pol metra"),
        ("1 i 2", "jedan i dva"),
        ("2 i po potrebi", "dva i po potrebi"),
    ]);
}

/// The abbreviation of a century is written out in the case of its ordinal (I-215; the
/// maintainer's answer of 2026-12-28); in Slovenian it stays as written (I-211).
#[test]
fn the_abbreviation_of_a_century_is_written_out() {
    let cases = [
        ("Crkva iz 18. st. u Splitu", "Crkva iz osamnaestog stoljeća u Splitu"),
        ("u 20. st.", "u dvadesetom stoljeću."),
        ("početkom 19. st.", "početkom devetnaestog stoljeća."),
        ("druga polovica 19. st.", "druga polovica devetnaestog stoljeća."),
        ("19. st. donosi", "devetnaesto stoljeće donosi"),
        ("pred 20. st.", "pred dvadesetim stoljećem."),
        ("u ranom 19. st. grad raste", "u ranom devetnaestom stoljeću grad raste"),
        ("katedrala 13. st.", "katedrala trinaestog stoljeća."),
        ("u 19.st. i kasnije", "u devetnaestom stoljeću i kasnije"),
        ("u 5. st. pr. Kr.", "u petom stoljeću pr. Kr."),
        // The case is that before the first number
        ("od 15. do 18. st.", "od petnaestog do osamnaestog stoljeća."),
        ("u 15. i 16. st.", "u petnaestom i šesnaestom stoljeću."),
        ("između 15. i 18. st.", "između petnaestog i osamnaestog stoljeća."),
        ("između 15. st. i 18. st.", "između petnaestog stoljeća i osamnaestog stoljeća."),
        ("kroz cijelo 19. st. raste", "kroz cijelo devetnaesto stoljeće raste"),
        ("sagrađena 13. st.", "sagrađena trinaestog stoljeća."),
        ("krajem 19. i početkom 20. st.", "krajem devetnaestog i početkom dvadesetog stoljeća."),
        ("poč. 19. st. raste", "poč. devetnaestog stoljeća raste"),
        ("na prijelazu iz 19. u 20. st.", "na prijelazu iz devetnaestog u dvadeseto stoljeće."),
        ("na prijelazu 19. u 20. st.", "na prijelazu devetnaestog u dvadeseto stoljeće."),
        ("Umro je 1645. U 19. st.", "Umro je tisuću šesto četrdeset pet. U devetnaestom stoljeću."),
        // Its period ends the sentence only before a capital and at the end of a line
        ("iz 18. st., kad", "iz osamnaestog stoljeća, kad"),
        ("(18. st.) u", "(osamnaesto stoljeće) u"),
        ("iz 9. st. (slika)", "iz devetog stoljeća (slika)"),
        ("iz 9. st. Crkva", "iz devetog stoljeća. Crkva"),
        ("iz 9. st.\nCrkva", "iz devetog stoljeća.\nCrkva"),
        // The paragraph of a law, a burn, and what has no period
        ("Prema čl. 118. st. 1. ovog zakona", "Prema čl. sto osamnaestom st. prvom ovog zakona"),
        ("čl. 5. st. ovog zakona", "čl. peti st. ovog zakona"),
        ("U 2. st. istog članka", "U drugom st. istog članka"),
        ("opekline 2. st.", "opekline drugog st."),
        ("Temperatura je 18 st.", "Temperatura je osamnaest st."),
    ];
    for (text, expected) in cases {
        for language in [Croatian, Bosnian] {
            let expected =
                if language == Bosnian { expected.replace("tisuću", "hiljadu") } else { expected.to_owned() };
            assert_eq!(numbers(language, text).replace("  ", " "), expected, "{language:?} {text}");
        }
    }
    for (text, expected) in [
        ("Crkva iz 18. st. u Beogradu", "Crkva iz osamnaestog stoleća u Beogradu"),
        ("u 20. st.", "u dvadesetom stoleću."),
        ("из 18. ст. у Београду", "из osamnaestog stoleća у Београду"),
        ("sredinom 13. stolj. gradi se", "sredinom trinaestog stoljeća gradi se"),
    ] {
        assert_eq!(numbers(Serbian, text).replace("  ", " "), expected, "{text}");
    }
    assert_slovenian(&[
        // The tester's answer of 2026-12-29 (ISSUES.md I-330)
        ("iz 18. st.", "iz osemnajstega stoletja."),
        ("Tradicija iz 19. st. ne pride več", "Tradicija iz devetnajstega stoletja ne pride več"),
        ("v 20. st.", "v dvajsetem stoletju."),
        ("v 11. st. in je bil", "v enajstem stoletju in je bil"),
        ("konec 19. st.", "konec devetnajstega stoletja."),
        ("v 15. in 16. st.", "v petnajstem in šestnajstem stoletju."),
        ("med 5. in 9. stol. v Perziji", "med petim in devetim stoletjem v Perziji"),
        ("med 15. st. in 18. st.", "med petnajstim stoletjem in osemnajstim stoletjem."),
        ("proti 20. st.", "proti dvajsetemu stoletju."),
        ("pred 5. st. pr. n. št.", "pred petim stoletjem pr. n. št."),
        ("v celotnem 19. st. je", "v celotnem devetnajstem stoletju je"),
        ("na prehodu iz 19. v 20. st.", "na prehodu iz devetnajstega v dvajseto stoletje."),
        ("v 2. pol. 19. st. je", "v drugi pol. devetnajstega stoletja je"),
        ("18. st. je", "osemnajsto stoletje je"),
        ("iz 18. st., ko", "iz osemnajstega stoletja, ko"),
        ("iz 9. st. Cerkev", "iz devetega stoletja. Cerkev"),
        // A degree
        ("opekline 2. st.", "opekline drugega st."),
        ("študij 2. st.", "študij drugega st."),
    ]);
}

/// A century in Roman numerals is read as one in Arabic (I-218; the maintainer's answer of
/// 2026-12-28), also where the noun comes after several of them.
#[test]
fn a_century_in_roman_numerals_is_an_ordinal() {
    let same = [
        ("U XIX. stoljeću bilo je mirno.", "U 19. stoljeću bilo je mirno."),
        ("Crkva iz XVIII. st. u Splitu", "Crkva iz 18. st. u Splitu"),
        ("u XIX. st.", "u 19. st."),
        ("u XVIII. i XIX. stoljeću", "u 18. i 19. stoljeću"),
        ("u XVI., XVII. i XVIII. stoljeću", "u 16., 17. i 18. stoljeću"),
        ("od XV. do XVIII. stoljeća", "od 15. do 18. stoljeća"),
        ("XVI.–XVII. stoljeće", "16.–17. stoljeće"),
        ("XVI-XVII vek", "16.-17. vek"),
        ("XVI/XVII. stoljeće", "16./17. stoljeće"),
        ("krajem XIX. i početkom XX. stoljeća", "krajem 19. i početkom 20. stoljeća"),
        ("krajem XIX. i u prvoj polovici XX. stoljeća", "krajem 19. i u prvoj polovici 20. stoljeća"),
        ("na prijelazu iz XIX. u XX. stoljeće", "na prijelazu iz 19. u 20. stoljeće"),
        ("XXI. stoljeće je počelo", "21. stoljeće je počelo"),
        ("u XIX veku", "u 19. veku"),
        ("U I veku nove ere", "U 1. veku nove ere"),
        ("u I i II veku", "u 1. i 2. veku"),
        ("u XIX vijeku", "u 19. vijeku"),
        ("XX век", "20. век"),
        ("у ХХ веку", "у 20. веку"),
        ("u V. stoljeću", "u 5. stoljeću"),
        ("U XIX. STOLJEĆU", "U 19. STOLJEĆU"),
    ];
    for language in [Croatian, Serbian, Bosnian] {
        for (roman, arabic) in same {
            assert_eq!(numbers(language, roman), numbers(language, arabic), "{language:?} {roman}");
        }
        for text in [
            "I u XX. stoljeću",
            "I XX. stoljeće",
            "I stoljeća prolaze",
            "I STOLJEĆA PROLAZE",
            "MI I VI VEKOVIMA",
            "XL stoljeća",
            "IIX. stoljeće",
            "AXIX. stoljeće",
        ] {
            let read = numbers(language, text);
            let first = text.split_inclusive(' ').next().unwrap();
            assert!(read.starts_with(first), "{language:?} {text}: {read}");
        }
        assert_eq!(numbers(language, "Petar II. i Pavao"), "Petar drugi i Pavao");
        assert_eq!(numbers(language, "Napoleon I. Stoljeće poslije"), "Napoleon prvi. Stoljeće poslije");
    }
    assert_eq!(numbers(Croatian, "U XIX. stoljeću"), "U devetnaestom stoljeću");
    assert_eq!(numbers(Croatian, "iz XVIII. st."), "iz osamnaestog stoljeća.");
    assert_eq!(numbers(Serbian, "у XIX веку"), "у devetnaestom веку");
    assert_eq!(numbers(Serbian, "Grad u ranom XIX veku"), "Grad u ranom devetnaestom veku");
    assert_eq!(numbers(Serbian, "XXI veku"), "dvadeset prvom veku");
    assert_eq!(numbers(Serbian, "pred 20. vekom"), "pred dvadesetim vekom");
    assert_eq!(numbers(Bosnian, "u ranom XIX vijeku"), "u ranom devetnaestom vijeku");
    assert_eq!(numbers(Croatian, "u drami A i XX. stoljeću"), "u drami A i dvadesetom stoljeću");
    assert_slovenian(&[
        ("v XIX. stoletju", "v devetnajstem stoletju"),
        ("V začetku XX. stoletja", "V začetku dvajsetega stoletja"),
        ("v XVIII. in XIX. stoletju", "v osemnajstem in devetnajstem stoletju"),
        ("cerkev iz XVIII. st.", "cerkev iz osemnajstega stoletja."),
        ("V stoletju, ki prihaja", "V stoletju, ki prihaja"),
        ("V in XX. stoletju", "V in dvajsetem stoletju"),
        ("II. svetovna vojna", "druga svetovna vojna"),
    ]);
}

/// Before a person that is counted the number has the case of the noun, where a verb asks
/// for it and behind 1 alone (I-214).
#[test]
fn one_person_that_is_an_object_is_in_the_genitive() {
    assert_southern(&[
        ("Vidim 21 učenika", "Vidim dvadeset jednog učenika"),
        ("Odbor ima 21 člana", "Odbor ima dvadeset jednog člana"),
        ("Imamo 101 zastupnika", "Imamo sto jednog zastupnika"),
        ("Imamo 1 učenika", "Imamo jednog učenika"),
        ("Zaposlili su 31 kuhara", "Zaposlili su trideset jednog kuhara"),
        ("Nema 1 profesora", "Nema jednog profesora"),
        ("cijena za 1 studenta", "cijena za jednog studenta"),
        // What the maintainer wrote in the listening test
        ("Nedostaje 21 učenik i 21 knjiga", "Nedostaje dvadeset jedan učenik i dvadeset jedna knjiga"),
        ("Traje 21 sekundu", "Traje dvadeset jednu sekundu"),
        ("Uzmi 3x1 tabletu dnevno", "Uzmi tri puta jednu tabletu dnevno"),
        // No object, no person, and a noun that is a feminine nominative too
        ("U razredu ima 21 učenika", "U razredu ima dvadeset jedan učenika"),
        ("Vidim 21 studenata", "Vidim dvadeset jedan studenata"),
        ("Imamo 21 upitnika", "Imamo dvadeset jedan upitnika"),
        ("1 mačka", "jedna mačka"),
        ("1 susjeda", "jedna susjeda"),
        ("s 1 učenikom", "s jednim učenikom"),
    ]);
}

/// The first number of a range is in the case of its preposition before the sign of a unit
/// and before an abbreviation too (I-212).
#[test]
fn a_range_before_a_unit_is_in_the_case_of_the_preposition() {
    for (text, expected) in [
        ("od 1 do 2 €", "od jednog do dva eura"),
        ("od 1–2 €", "od jednog do dva eura"),
        ("između 1 i 2 €", "između jednog i dva eura"),
        ("od 21 do 25 €", "od dvadeset jednog do dvadeset pet eura"),
        ("za 1 do 2 €", "za jedan do dva eura"),
        ("1 do 2 €", "jedan do dva eura"),
        ("od 1 do 2 %", "od jedan do dva posto"),
        ("od 1 do 2 °C", "od jednog do dva stupnja Celzija"),
        ("od 1 do 2 kn", "od jedne do dvije kn"),
        ("od 1 do 2 kg", "od jednog do dva kg"),
        ("od 1 do 2 GB", "od jednog do dva GB"),
        ("od 1 do 2 h", "od jedan do dva h"),
        ("od 1 do 2 min", "od jedne do dvije min"),
    ] {
        assert_eq!(numbers(Croatian, text), expected, "{text}");
    }
    assert_eq!(numbers(Serbian, "od 1 do 2 €"), "od jednog do dva evra");
    assert_eq!(numbers(Bosnian, "od 1 do 2 kn"), "od jedne do dvije kn");
}

/// The names of programs are looked up in a time that grows with the text and not with its
/// square (I-203): only the words right before a version are rewritten, all in one go.
#[test]
fn the_versions_of_a_long_text_are_rewritten_once() {
    use super::versioned_programs;
    use std::cell::Cell;
    let (calls, bytes) = (Cell::new(0), Cell::new(0));
    let rewrite = |text: &str| {
        calls.set(calls.get() + 1);
        bytes.set(bytes.get() + text.len());
        text.replace("Windows", "Vindous").replace("Voice Over", "Vojs Over")
    };
    let text: String = (0..5000)
        .map(|i| format!("Redak {i} za Windows 8.1. i za iOS 18.2 ide dalje, a Voice Over 5.3 čita šđž. "))
        .collect();
    assert_eq!(versioned_programs(&text, rewrite), ["Vindous"]);
    assert_eq!(calls.get(), 1);
    assert!(bytes.get() < 2 * text.len(), "{} of {}", bytes.get(), text.len());
    assert!(versioned_programs("Bez broja, 5 i 6.", |_| unreachable!()).is_empty());
}

/// A Roman numeral is read as the ordinary number in its place (I-220; the maintainer's
/// answers of 2026-12-28).
#[test]
fn a_roman_numeral_is_read_as_the_ordinary_number() {
    let same = [
        ("II. svjetski rat", "2. svjetski rat"),
        ("Nakon II. svjetskog rata došao je mir.", "Nakon 2. svjetskog rata došao je mir."),
        ("u II. svjetskom ratu", "u 2. svjetskom ratu"),
        ("II. Svjetski rat je počeo.", "2. svjetski rat je počeo."),
        ("I. i II. svjetski rat", "1. i 2. svjetski rat"),
        ("II. Vatikanski koncil", "2. vatikanski koncil"),
        ("III. gimnazija", "3. gimnazija"),
        ("Ide u V. gimnaziju.", "Ide u 5. gimnaziju."),
        ("I. gimnazija", "1. gimnazija"),
        ("XXI. olimpijske igre", "21. olimpijske igre"),
        ("Ušli su u II. svjetski rat.", "Ušli su u 2. svjetski rat."),
        ("od I. do IV. razreda", "od 1. do 4. razreda"),
        ("I.–IV. razred", "1.–4. razred"),
        ("u I., II. i III. razredu", "u 1., 2. i 3. razredu"),
        ("I-IV razred", "1.-4. razred"),
        ("u II svetskom ratu", "u 2. svetskom ratu"),
        ("VI razred", "6. razred"),
        ("у II светском рату", "у 2. светском рату"),
        ("Glava III. Ustava", "Glava 3. Ustava"),
        ("Glava V", "Glava 5"),
        ("Vidi glavu III.", "Vidi glavu 3."),
        ("Poglavlje IV", "Poglavlje 4"),
        ("Rocky II", "Rocky 2"),
        ("Final Fantasy VII je igra.", "Final Fantasy 7 je igra."),
        ("dijabetes tipa II", "dijabetes tipa 2"),
        ("II. Metode", "2. Metode"),
        ("XX-og stoljeća", "20-og stoljeća"),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (roman, arabic) in same {
            assert_eq!(numbers(language, roman), numbers(language, arabic), "{language:?} {roman}");
        }
    }
    // (an adjective in -ski is no dative: not drugoj)
    for (text, expected) in [
        ("Ušli su u II. svjetski rat.", "Ušli su u drugi svjetski rat."),
        ("ulaže se u 2. mirovinski stup", "ulaže se u drugi mirovinski stup"),
        ("na 1. politički skup", "na prvi politički skup"),
        ("u 1. točki", "u prvoj točki"),
    ] {
        assert_eq!(numbers(Language::Croatian, text), expected);
    }
    for (roman, arabic) in [
        ("II. svetovna vojna", "2. svetovna vojna"),
        ("po II. svetovni vojni", "po 2. svetovni vojni"),
        ("v V. razredu", "v 5. razredu"),
        ("I. in II. svetovna vojna", "1. in 2. svetovna vojna"),
        ("IX. simfonija", "9. simfonija"),
        ("poglavje IV", "poglavje 4"),
        ("Clio II je hiter.", "Clio 2 je hiter."),
    ] {
        assert_eq!(numbers(Language::Slovenian, roman), numbers(Language::Slovenian, arabic), "{roman}");
    }
}

/// What only looks like a Roman numeral stays: initials, the conjunction, the Slovenian
/// preposition, the pronoun, letters of a longer name (I-220).
#[test]
fn initials_and_letters_are_no_roman_numerals() {
    for text in [
        "I. Kant i V. Nazor",
        "Ivan V. Petrović",
        "Ivan V. uhićen je.",
        "Ivan V. Hrvatska pošta",
        "Damir V. osuđen je na godinu dana.",
        "Optuženi Marko I. priznao je krivnju.",
        "Marko I. je svjedok.",
        "V. d. direktora",
        "I druga pitanja",
        "MARKO I PETAR",
        "PETAR I MARKO",
        "VI ste rekli da.",
        "Kad VI kažete.",
        "VI RADITE",
        "V-Ships",
        "Cesta XXII/A",
        "iPhone X i Windows XP",
        "XX kromosomi",
        "Kristal I. G. je tvrtka",
        "manje ljudi u V. Britaniji",
        "Vitamin C, DVD i CD",
    ] {
        for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
            assert_eq!(numbers(language, text), text, "{language:?}");
        }
    }
    for text in [
        "V Ljubljani je lepo.",
        "V razredu je tiho.",
        "V. d. direktorja",
        "skupina N. A. Š. I. kakršne koli",
        "Osumljeni J. V. prihulil se je.",
        "Karel V Ljubljani",
        "I. Kant",
        "V. lantana, V. rufidilum in V. sargentii",
        "V TOREK",
    ] {
        assert_eq!(numbers(Language::Slovenian, text), text);
    }
}

/// The number of a ruler is an ordinal in the case of the name, with and without its period,
/// in Roman and in ordinary numerals (I-220).
#[test]
fn rulers_have_their_ordinal_in_every_case() {
    let south = [
        ("Papa Ivan Pavao II. je došao.", "Papa Ivan Pavao drugi je došao."),
        ("Pape Ivana Pavla II.", "Pape Ivana Pavla drugog."),
        ("Posjet pape Ivana Pavla II. trajao je dugo.", "Posjet pape Ivana Pavla drugog trajao je dugo."),
        ("O Ivanu Pavlu II. pišu svi.", "O Ivanu Pavlu drugom pišu svi."),
        ("O Ivanu Pavlu 2. pišu svi.", "O Ivanu Pavlu drugom pišu svi."),
        ("S Ivanom Pavlom II. u Rimu", "S Ivanom Pavlom drugim u Rimu"),
        ("Kraljica Elizabeta II.", "Kraljica Elizabeta druga."),
        ("smrt Elizabete II., kraljice", "smrt Elizabete druge, kraljice"),
        ("Kraljici Elizabeti II. pišu.", "Kraljici Elizabeti drugoj pišu."),
        ("s kraljicom Elizabetom III.", "s kraljicom Elizabetom trećom."),
        ("Petar II Petrović Njegoš", "Petar drugi Petrović Njegoš"),
        ("Petar I Karađorđević", "Petar prvi Karađorđević"),
        ("Aleksandar I. Karađorđević", "Aleksandar prvi Karađorđević"),
        ("Karlo V. Habsburški", "Karlo peti Habsburški"),
        ("Luj XIV. Hrvatska enciklopedija", "Luj četrnaesti. Hrvatska enciklopedija"),
        ("Pismo Filipu V. Španjolskom", "Pismo Filipu petom Španjolskom"),
        ("majka Hermana II. Celjskog", "majka Hermana drugog Celjskog"),
        ("unuk Stjepana I. Kotromanića", "unuk Stjepana prvog Kotromanića"),
        ("Tvrtko I. vladao je Bosnom.", "Tvrtko prvi vladao je Bosnom."),
        ("Zdravlje Đure VI. pogoršalo se.", "Zdravlje Đure šestog pogoršalo se."),
        ("Viktor-Amadej II. napada", "Viktor-Amadej drugi napada"),
        ("Maksimilijan II. Emanuel, izbornik", "Maksimilijan drugi Emanuel, izbornik"),
        ("Milan Obrenović IV bio je kralj.", "Milan Obrenović četvrti bio je kralj."),
        ("djeca Luja XIV. i Filipa V.", "djeca Luja četrnaestog i Filipa petog."),
        ("Franjo Josip I. bio je car.", "Franjo Josip prvi bio je car."),
        ("za cara Franje Josipa I.", "za cara Franje Josipa prvog."),
        ("Papa Pio XII. umro je.", "Papa Pio dvanaesti umro je."),
        ("Luj XIV.", "Luj četrnaesti."),
        ("Luj 14.", "Luj četrnaesti."),
        ("kralj Artabaz II. vladao je", "kralj Artabaz drugi vladao je"),
        ("PAPA IVAN PAVAO II.", "PAPA IVAN PAVAO drugi."),
        ("Петар II Петровић Његош", "Петар drugi Петровић Његош"),
    ];
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (text, expected) in south {
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
        // No rulers: a list, a day, the letter of a surname
        assert_eq!(numbers(language, "1. Luj 2. Henrik 3. Karlo"), "jedan. Luj dva. Henrik tri. Karlo");
        assert!(!numbers(language, "Dao je Ivanu 2. jabuku.").contains("drugom"));
    }
    for (text, expected) in [
        ("Papež Janez Pavel II. je prišel.", "Papež Janez Pavel drugi je prišel."),
        ("Papeža Janeza Pavla II.", "Papeža Janeza Pavla drugega."),
        ("O papežu Janezu Pavlu II. pišejo.", "O papežu Janezu Pavlu drugem pišejo."),
        ("Papežu Janezu Pavlu II. so pisali.", "Papežu Janezu Pavlu drugemu so pisali."),
        ("z Janezom Pavlom II. v Rimu", "z Janezom Pavlom drugim v Rimu"),
        ("Kraljico Elizabeto III. so videli.", "Kraljico Elizabeto tretjo so videli."),
        ("Kraljici Elizabeti II.", "Kraljici Elizabeti drugi."),
        ("Karel V. Habsburški", "Karel peti Habsburški"),
        ("hči Hermana II. Celjskega", "hči Hermana drugega Celjskega"),
        ("Friderik III. Modri", "Friderik tretji Modri"),
        ("pod poveljstvom Bazilija II. napadli", "pod poveljstvom Bazilija drugega napadli"),
        ("Papeža Janeza Pavla 2.", "Papeža Janeza Pavla drugega."),
    ] {
        assert_eq!(numbers(Language::Slovenian, text), expected);
    }
}

/// The period and the slash of a Roman numeral come back also where the character before it
/// has more bytes than one, a quotation mark, a dash or a no-break space: until 2026-12-28
/// that was a panic (ISSUES.md I-221).
#[test]
fn a_carried_period_behind_a_numeral_and_any_sign() {
    use super::restore_carried_signs as restore;
    for before in ["„", "»", "–", "\u{A0}", "(", "\"", "‑", "→ ", "č ", ""] {
        assert_eq!(restore(&format!("{before}XIX\u{2024}\u{FF0F}XX. stoljeće")), format!("{before}XIX./XX. stoljeće"));
        assert_eq!(restore(&format!("{before}I\u{2024}, II. razred")), format!("{before}I., II. razred"));
    }
}

/// A long line of letters or of numerals is read in a time that grows with its length, not
/// with its square: seconds for 12 KB until 2026-12-28 (ISSUES.md I-222, I-223).
#[test]
fn long_lines_of_numerals_and_letters_are_read_at_once() {
    let long = [
        "V ".repeat(12_000),
        "II ".repeat(8_000),
        "KRALJ II ".repeat(3_000),
        "a1b2c3".repeat(6_000),
        "Ivan V. ".repeat(3_000),
        "1. i ".repeat(5_000),
    ];
    for language in Language::ALL {
        for text in &long {
            let begin = std::time::Instant::now();
            numbers(language, text);
            // (a fiftieth of it on the machine this was written on)
            assert!(begin.elapsed().as_secs() < 10, "{language:?} {}: {:?}", &text[..8], begin.elapsed());
        }
    }
}

/// VI, I and IV are numbers only where something beside them says so: VI is the pronoun, I the
/// conjunction, IV the intravenous drip (ISSUES.md I-224, I-225, I-228).
#[test]
fn a_numeral_that_is_also_a_word_needs_a_reason() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for text in [
            "Kako ste VI danas?",
            "To ste VI.",
            "TO STE VI.",
            "nego VI krivi",
            "Kako VI?",
            "Mislite VI?",
            "Mogu li VI pomoći?",
            "Marko i VI",
            "Knjige I Filmovi",
            "Kategorije I Oznake",
            "Ivan I Ana",
            "Petar I Marija",
            "Tom I Jerry",
            "Pacijent prima IV infuziju.",
            "IV terapija",
            "Terapija IV",
            "Lijek se daje IV.",
            "na IV antibioticima",
        ] {
            assert_eq!(numbers(language, text), text, "{language:?}");
        }
        for (text, expected) in [
            ("VI razred", "šesti razred"),
            ("Glava VI", "Glava šest"),
            ("Final Fantasy VI", "Final Fantasy šest"),
            ("Henrik VI", "Henrik šesti"),
            ("Glava I Opće odredbe", "Glava jedan Opće odredbe"),
            ("Članak I Ustava", "Članak jedan Ustava"),
            ("Petar I Karađorđević", "Petar prvi Karađorđević"),
            ("IV", "četiri"),
            ("IV razred", "četvrti razred"),
            ("rak pluća stadija IV", "rak pluća stadija četiri"),
            ("Rocky IV", "Rocky četiri"),
            ("Galaxy S IV je tu", "Galaxy S četiri je tu"),
            ("o Galaxy S IV uređaju", "o Galaxy S četiri uređaju"),
            ("ljepota SGS-a IV je u tome", "ljepota SGS-a četiri je u tome"),
            ("vozi golf IV", "vozi golf četiri"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
    }
    for text in ["Kaj pa VI?", "Kako ste VI danes?", "Knjige V Ljubljani", "prejema IV infuzijo", "IV terapija"] {
        assert_eq!(numbers(Language::Slovenian, text), text);
    }
    assert_eq!(numbers(Language::Slovenian, "Del V Uvod"), "Del pet Uvod");
    assert_eq!(numbers(Language::Slovenian, "učenci osnovne šole IV"), "učenci osnovne šole štiri");
    assert_eq!(numbers(Language::Slovenian, "rak v stadiju IV"), "rak v stadiju štiri");
}

/// A first name and an initial are nobody's king for the name of a place, an amount, the age
/// or a word with the letters of one (ISSUES.md I-226), nor is Tom V. a volume (I-227).
#[test]
fn an_initial_is_a_ruler_only_beside_words_of_rulers() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (text, expected) in [
            ("Ivan V. iz Velike Gorice uhićen je.", ""),
            ("Petar I. Velika Gorica", ""),
            ("Ivan V. Slavonski Brod", ""),
            ("Ivan V. ozlijedio je kralježnicu.", ""),
            ("Ivan V. naslijedio je kuću.", ""),
            ("Ivan V. ukrao je dva bitkoina.", ""),
            ("Ivan V. trenira šah.", ""),
            ("Kraljevo je grad u kojem je uhićen Ivan V.", ""),
            ("Glumac Tom V. je došao.", ""),
            ("Ivan V. (34) iz Kraljevice uhićen je.", "Ivan V. (trideset četiri) iz Kraljevice uhićen je."),
            ("Tom V. (34) uhićen je.", "Tom V. (trideset četiri) uhićen je."),
            ("Petar I. Veliki", "Petar prvi Veliki"),
            ("Katarina II. Velika", "Katarina druga Velika"),
            ("Filip II. Makedonski", "Filip drugi Makedonski"),
            ("PETAR I. BIO JE KRALJ", "PETAR prvi. BIO JE KRALJ"),
            ("Petar I Oslobodilac", "Petar prvi Oslobodilac"),
            ("Ivan V. okrunjen je u Biogradu.", "Ivan peti okrunjen je u Biogradu."),
            ("tom V.", "tom pet."),
            ("Vidi tom V. enciklopedije", "Vidi tom pete enciklopedije"),
        ] {
            let expected = if expected.is_empty() { text } else { expected };
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
        assert!(numbers(language, "Ivan V. ukrao je 1200 eura.").starts_with("Ivan V. ukrao"), "{language:?}");
        assert!(numbers(language, "Petar I. umro je 1725. godine.").starts_with("Petar prvi umro"), "{language:?}");
    }
    for text in [
        "Janez V. iz Velikih Lašč je prišel.",
        "Janez V. živi v prestolnici.",
        "Marija V. je rodila s cesarskim rezom.",
        "Janez V. Velike Lašče",
    ] {
        assert_eq!(numbers(Language::Slovenian, text), text);
    }
    assert_eq!(
        numbers(Language::Slovenian, "Janez V. (45) iz Škofje Loke"),
        "Janez V. (petinštirideset) iz Škofje Loke"
    );
    assert!(numbers(Language::Slovenian, "Janez V. je ukradel 1200 evrov.").starts_with("Janez V. je"));
}

/// The letters behind the number of a plate are no ordinal, but a quarter behind a year is
/// one (ISSUES.md I-229).
#[test]
fn the_letters_of_a_number_plate_are_no_numeral() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for text in ["Vozilo ZG 1234 IV sletjelo je s ceste.", "Vozilo ST 456 II", "ZG 1234 V.", "Zaporka: 12 XX"] {
            let numeral = text.split(' ').find(|word| word.starts_with(['I', 'V', 'X'])).unwrap();
            assert!(numbers(language, text).contains(numeral), "{language:?} {}", numbers(language, text));
        }
        assert!(numbers(language, "u 2023 IV kvartal").ends_with("četvrti kvartal"), "{language:?}");
    }
}

/// 21 before a feminine noun in -a that the endings of the other genders took (ISSUES.md
/// I-230); Serbian and Bosnian planeta is feminine, the Croatian one the genitive of planet.
#[test]
fn feminine_nouns_behind_21_with_an_ending_of_another_gender() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for noun in
            "torta sala ruta zavjesa zavesa patrola katedrala ambulanta licenca gondola sonata skala četa žirafa kupola"
                .split(' ')
        {
            assert_eq!(numbers(language, &format!("21 {noun}")), format!("dvadeset jedna {noun}"), "{language:?}");
        }
        for noun in ["učenika", "vojnika", "tjedana", "mjesta", "profesora", "hotela"] {
            assert_eq!(numbers(language, &format!("21 {noun}")), format!("dvadeset jedan {noun}"), "{language:?}");
        }
    }
    assert_eq!(numbers(Language::Croatian, "21 planeta"), "dvadeset jedan planeta");
    assert_eq!(numbers(Language::Serbian, "21 planeta i 1 planeta"), "dvadeset jedna planeta i jedna planeta");
}

/// The number of a part of a law has the case of the part, not that of the demonstrative
/// behind it (ISSUES.md I-231).
#[test]
fn a_demonstrative_behind_a_label_is_not_counted() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (text, expected) in [
            ("Prilog 2. ovoj Uredbi", "Prilog drugi ovoj Uredbi"),
            ("Prilog II. ovoj Uredbi", "Prilog drugi ovoj Uredbi"),
            ("u Prilogu II. ovoj Uredbi", "u Prilogu drugom ovoj Uredbi"),
            ("prilozi 1. i 2. ovom ugovoru", "prilozi prvi i drugi ovom ugovoru"),
            ("Dodatak 1. ovom Ugovoru", "Dodatak prvi ovom Ugovoru"),
            ("aneks 3. tom ugovoru", "aneks treći tom ugovoru"),
            ("Dio 2. ovog zakona", "Dio drugi ovog zakona"),
            ("u dijelu 2. ovog ugovora", "u dijelu drugom ovog ugovora"),
            ("dio 3. toga zakona", "dio treći toga zakona"),
            ("dio 5. ovog mjeseca", "dio petog ovog mjeseca"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
        assert!(numbers(language, "dio 19. stoljeća").contains("devetnaestog"), "{language:?}");
    }
}

/// The ordinal before sv. and svj. counts the noun behind it; the abbreviation itself is
/// read as written (ISSUES.md I-232).
#[test]
fn the_world_wars_are_ordinals() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (text, expected) in [
            ("2. sv. rat", "drugi sv. rat"),
            ("II. sv. rat", "drugi sv. rat"),
            ("I. sv. rat", "prvi sv. rat"),
            ("u 2. sv. ratu", "u drugom sv. ratu"),
            ("u II. sv. ratu", "u drugom sv. ratu"),
            ("Za vrijeme II. svj. rata", "Za vrijeme drugog svj. rata"),
            ("nakon 1. sv. rata", "nakon prvog sv. rata"),
            ("Između I. i II. sv. rata", "Između prvog i drugog sv. rata"),
            ("1. i 2. sv. rat", "prvi i drugi sv. rat"),
            ("2. sv. prvenstvo", "drugo sv. prvenstvo"),
            ("1. sv. pričest", "prva sveta pričest"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
    }
    for (text, expected) in [
        ("2. sv. vojna", "druga sv. vojna"),
        ("II. sv. vojna", "druga sv. vojna"),
        ("med 2. sv. vojno", "med drugo sv. vojno"),
        ("po 2. sv. vojni", "po drugi sv. vojni"),
        ("v II. sv. vojni", "v drugi sv. vojni"),
        ("med I. in II. sv. vojno", "med prvo in drugo sv. vojno"),
    ] {
        assert_eq!(numbers(Language::Slovenian, text), expected);
    }
}

/// The o that joins a number to its word is said once, written or not (ISSUES.md I-233).
#[test]
fn the_joining_o_of_a_compound_is_said_once() {
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian] {
        for (text, expected) in [
            ("15-ogodišnjak", "petnaestogodišnjak"),
            ("15-godišnjak", "petnaestogodišnjak"),
            ("16-ogodišnjakinja", "šesnaestogodišnjakinja"),
            ("100-ogodišnjak", "stogodišnjak"),
            ("5-odnevni", "petodnevni"),
            ("6-omjesečni", "šestomjesečni"),
            ("3-osovinski", "troosovinski"),
            ("2-osni", "dvoosni"),
        ] {
            assert_eq!(numbers(language, text), expected, "{language:?}");
        }
    }
}

/// A number that begins with a zero is a telephone number only where its shape or a word beside
/// it says so (ISSUES.md I-237).
#[test]
fn identifiers_and_lottery_numbers_are_no_telephone_numbers() {
    assert_marked(&[
        (Croatian, "KLASA: 023-01/24-01/5", "KLASA: nula dvadeset tri-nula jedan/dvadeset četiri-nula jedan/pet"),
        (Serbian, "KLASA: 023-01/24-01/5", "KLASA: nula dvadeset tri-nula jedan/dvadeset četiri-nula jedan/pet"),
        (Bosnian, "KLASA: 023-01/24-01/5", "KLASA: nula dvadeset tri-nula jedan/dvadeset četiri-nula jedan/pet"),
        (Croatian, "Dobitni brojevi 07 11 23 30", "Dobitni brojevi nula sedam jedanaest dvadeset tri trideset"),
        (Croatian, "Radno vrijeme 08-10 14-16", "Radno vrijeme osam do deset četrnaest do šesnaest"),
        (Slovenian, "Št. 030-12/2023/4", "Številka nič trideset-dvanajst/dva tisoč triindvajset/štiri"),
        (Croatian, "Tel. 01 23 45 67 8", "Tel. nula jedan, dvjesto trideset četiri, pet tisuća šesto sedamdeset osam"),
        (Croatian, "021/33-44-55", "nula dvadeset jedan, tristo trideset četiri, četiristo pedeset pet"),
        (Slovenian, "Tel. 01 23 45 67 8", "Tel. nič ena, dvesto štiriintrideset, pet tisoč šeststo oseminsedemdeset"),
    ]);
}

/// The scale of a map with its thousands set off is no clock time (ISSUES.md I-238).
#[test]
fn the_scale_of_a_map_is_one_number() {
    assert_marked(&[
        (Croatian, "Mjerilo 1:25 000", "Mjerilo jedan:dvadeset pet tisuća"),
        (Serbian, "Mjerilo 1:25 000", "Mjerilo jedan:dvadeset pet hiljada"),
        (Bosnian, "Mjerilo 1:25 000", "Mjerilo jedan:dvadeset pet hiljada"),
        (Slovenian, "Mjerilo 1:25 000", "Mjerilo ena:petindvajset tisoč"),
        (Croatian, "Mjerilo 1:25.000", "Mjerilo jedan:dvadeset pet tisuća"),
        (Serbian, "Mjerilo 1:25.000", "Mjerilo jedan:dvadeset pet hiljada"),
        (Bosnian, "Mjerilo 1:25.000", "Mjerilo jedan:dvadeset pet hiljada"),
        (Slovenian, "Mjerilo 1:25.000", "Mjerilo ena:petindvajset tisoč"),
        (
            Croatian,
            "Mjerilo 1:50 000, 1:100 000 i 1:25000",
            "Mjerilo jedan:pedeset tisuća, jedan:sto tisuća i jedan:dvadeset pet tisuća",
        ),
        (Croatian, "Karta 1:250.000", "Karta jedan:dvjesto pedeset tisuća"),
        (Croatian, "Pobijedili su 1:25", "Pobijedili su jedan ¦ dvadeset pet"),
        (Croatian, "u 12:30", "u dvanaest ¦ trideset"),
    ]);
}

/// A dash with a blank on both sides joins two dates as one without them (ISSUES.md I-239).
#[test]
fn two_dates_with_a_dash_between_blanks_are_a_range() {
    assert_marked(&[
        (
            Croatian,
            "15. 3. – 20. 3. 2024.",
            "petnaestog ¦ trećeg do dvadesetog ¦ trećeg ¦ dvije tisuće dvadeset četvrte.",
        ),
        (
            Slovenian,
            "15. 3. – 20. 3. 2024.",
            "petnajstega ¦ tretjega do dvajsetega ¦ tretjega ¦ dva tisoč štiriindvajset.",
        ),
        (
            Croatian,
            "1.7.2024. - 31.8.2024.",
            "prvog ¦ sedmog ¦ dvije tisuće dvadeset četvrte do trideset prvog ¦ osmog ¦ dvije tisuće dvadeset četvrte.",
        ),
        (
            Slovenian,
            "1.7.2024. - 31.8.2024.",
            "prvega ¦ sedmega ¦ dva tisoč štiriindvajset do enaintridesetega ¦ osmega ¦ dva tisoč štiriindvajset.",
        ),
        (Croatian, "1. 8. - 15. 8.", "prvog ¦ osmog do petnaestog ¦ osmog."),
        (Serbian, "1. 8. - 15. 8.", "prvog ¦ osmog do petnaestog ¦ osmog."),
        (Bosnian, "1. 8. - 15. 8.", "prvog ¦ osmog do petnaestog ¦ osmog."),
        (Slovenian, "1. 8. - 15. 8.", "prvega ¦ osmega do petnajstega ¦ osmega."),
        (Croatian, "15.3.–20.3.2024.", "petnaestog ¦ trećeg do dvadesetog ¦ trećeg ¦ dvije tisuće dvadeset četvrte."),
        (
            Croatian,
            "20. 12. - 10. 1. 2025.",
            "dvadesetog ¦ dvanaestog do desetog ¦ prvog ¦ dvije tisuće dvadeset pete.",
        ),
        (Croatian, "15/3/06 - 21/3/06", "petnaestog ¦ trećeg ¦ šeste do dvadeset prvog ¦ trećeg ¦ šeste"),
    ]);
}

/// Opening hours by the word of time beside them, with a period or a colon, with the sign of the
/// hour on one side or on both (ISSUES.md I-240).
#[test]
fn opening_hours_with_blanks_around_the_dash() {
    assert_marked(&[
        (Croatian, "Radno vrijeme: 8.00 - 16.00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Serbian, "Radno vrijeme: 8.00 - 16.00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Bosnian, "Radno vrijeme: 8.00 - 16.00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Croatian, "Radno vrijeme: 8:00 - 16:00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Serbian, "Radno vrijeme: 8:00 - 16:00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Bosnian, "Radno vrijeme: 8:00 - 16:00", "Radno vrijeme: osam ¦ nula nula do šesnaest ¦ nula nula"),
        (Slovenian, "Delovni čas: 8.00 - 16.00", "Delovni čas: osem ¦ nič nič do šestnajst ¦ nič nič"),
        (Slovenian, "Delovni čas: 8:00 - 16:00", "Delovni čas: osem ¦ nič nič do šestnajst ¦ nič nič"),
        (Croatian, "Otvoreno 13:30h - 15:45", "Otvoreno trinaest ¦ trideset h do petnaest ¦ četrdeset pet"),
        (Croatian, "Otvoreno 8h - 16h", "Otvoreno osam h do šesnaest h"),
        (Croatian, "Ocjena 8.50 - odličan", "Ocjena osam·pedeset - odličan"),
        (Croatian, "9:00 – 11:30", "devet ¦ nula nula do jedanaest ¦ trideset"),
        (Croatian, "8:30 - 16:00", "osam ¦ trideset - šesnaest ¦ nula nula"),
    ]);
}

/// The hours of a shift, 08-16h and 00-24, in a range (ISSUES.md I-241).
#[test]
fn hours_with_a_zero_in_front_are_a_range() {
    assert_marked(&[
        (Croatian, "08-16h", "osam do šesnaest h"),
        (Slovenian, "08-16h", "osem do šestnajst h"),
        (Croatian, "od 8-16h", "od osam do šesnaest h"),
        (Slovenian, "od 8-16h", "od osem do šestnajst h"),
        (Croatian, "22-06h", "dvadeset dva do šest h"),
        (Croatian, "Dežurna ljekarna 00-24", "Dežurna ljekarna nula do dvadeset četiri"),
        (Croatian, "Radno vrijeme: 08-16", "Radno vrijeme: osam do šesnaest"),
        (Slovenian, "Odprto 08-16h", "Odprto osem do šestnajst h"),
        (Croatian, "Šifra 08-16", "Šifra nula osam-šesnaest"),
    ]);
}

/// The word before two numbers says that the dash between them is a range (ISSUES.md I-242).
#[test]
fn a_dash_between_blanks_behind_od_is_do() {
    assert_marked(&[
        (Croatian, "od 100 - 200", "od sto do dvjesto"),
        (Serbian, "od 100 - 200", "od sto do dvesta"),
        (Bosnian, "od 100 - 200", "od sto do dvjesto"),
        (Slovenian, "od 100 - 200", "od sto do dvesto"),
        (Croatian, "od 9 - 17 sati", "od devet do sedamnaest sati"),
        (Slovenian, "od 9 - 17 ure", "od devet do sedemnajst ure"),
        (Croatian, "od 1.000 - 2.000 eura", "od tisuću do dvije tisuće eura"),
        (Croatian, "od 1,5 - 2,5 m", "od jedan zarez pet do dva zarez pet m"),
        (Croatian, "od 10 % - 20 %", "od deset posto do dvadeset posto"),
        (Croatian, "između 6 - 8 sati", "između šest i osam sati"),
        (Croatian, "između 2 °C - 8 °C", "između dva stupnja Celzija i osam stupnjeva Celzija"),
        (Slovenian, "med 2 °C - 8 °C", "med dvema stopinjama Celzija in osmimi stopinjami Celzija"),
        (Slovenian, "med 6 - 8 stopinj", "med šest in osem stopinj"),
        (Croatian, "Karta 20 - Novo", "Karta dvadeset - Novo"),
    ]);
}

/// A month with a capital, or in capitals, behind its day (ISSUES.md I-243); a name that is
/// spelled like a month stays one.
#[test]
fn a_month_with_a_capital_makes_a_date() {
    assert_marked(&[
        (Croatian, "Koncert je 12. TRAVNJA 2024.", "Koncert je dvanaestog travnja dvije tisuće dvadeset četvrte."),
        (Serbian, "Koncert je 12. TRAVNJA 2024.", "Koncert je dvanaestog travnja dve hiljade dvadeset četvrte."),
        (Bosnian, "Koncert je 12. TRAVNJA 2024.", "Koncert je dvanaestog travnja dvije hiljade dvadeset četvrte."),
        (Croatian, "7. Listopada 2026.", "sedmog listopada dvije tisuće dvadeset šeste."),
        (Serbian, "7. Listopada 2026.", "sedmog listopada dve hiljade dvadeset šeste."),
        (Bosnian, "7. Listopada 2026.", "sedmog listopada dvije hiljade dvadeset šeste."),
        (Serbian, "14. Decembra 2006. godine", "četrnaestog decembra dve hiljade šeste godine"),
        (Slovenian, "7. Oktobra 2026", "sedmega oktobra dva tisoč šestindvajset"),
        (Slovenian, "OD 1. DO 5. APRILA", "OD prvega do petega aprila"),
        (Croatian, "10.-15. SVIBNJA", "desetog do petnaestog svibnja"),
        (Croatian, "OD 1. DO 5. TRAVNJA", "OD prvog do petog travnja"),
        (Croatian, "do 1. Siječnja 2016.", "do prvog siječnja dvije tisuće šesnaeste."),
        (Croatian, "5. Maja 2024.", "petog maja dvije tisuće dvadeset četvrte."),
        (Croatian, "1. Marta Horvat", "jedan. Marta Horvat"),
        (Croatian, "1. MAJA HORVAT", "jedan. MAJA HORVAT"),
        (Croatian, "1. Lipa", "jedan. Lipa"),
    ]);
}

/// 1 and 2 agree with the word behind an adverb (ISSUES.md I-244).
#[test]
fn an_adverb_stands_between_the_number_and_its_noun() {
    assert_marked(&[
        (Croatian, "1 teško ozlijeđena osoba", "jedna teško ozlijeđena osoba"),
        (Serbian, "1 teško ozlijeđena osoba", "jedna teško ozlijeđena osoba"),
        (Bosnian, "1 teško ozlijeđena osoba", "jedna teško ozlijeđena osoba"),
        (Croatian, "2 teško ozlijeđene osobe", "dvije teško ozlijeđene osobe"),
        (Serbian, "2 teško ozlijeđene osobe", "dve teško ozlijeđene osobe"),
        (Bosnian, "2 teško ozlijeđene osobe", "dvije teško ozlijeđene osobe"),
        (Croatian, "1 vrlo velika kuća", "jedna vrlo velika kuća"),
        (Serbian, "1 vrlo velika kuća", "jedna vrlo velika kuća"),
        (Bosnian, "1 vrlo velika kuća", "jedna vrlo velika kuća"),
        (Croatian, "2 malo veće kuće", "dvije malo veće kuće"),
        (Serbian, "2 malo veće kuće", "dve malo veće kuće"),
        (Bosnian, "2 malo veće kuće", "dvije malo veće kuće"),
        (Croatian, "1 malo dijete", "jedno malo dijete"),
        (Serbian, "1 malo dijete", "jedno malo dijete"),
        (Bosnian, "1 malo dijete", "jedno malo dijete"),
        (Croatian, "za 1-2 teško ozlijeđene osobe", "za jednu do dvije teško ozlijeđene osobe"),
        (Serbian, "za 1-2 teško ozlijeđene osobe", "za jednu do dve teško ozlijeđene osobe"),
        (Bosnian, "za 1-2 teško ozlijeđene osobe", "za jednu do dvije teško ozlijeđene osobe"),
        (Croatian, "1 malo kasnije", "jedan malo kasnije"),
        (Serbian, "1 malo kasnije", "jedan malo kasnije"),
        (Bosnian, "1 malo kasnije", "jedan malo kasnije"),
        (Croatian, "1 vrlo često", "jedan vrlo često"),
        (Serbian, "1 vrlo često", "jedan vrlo često"),
        (Bosnian, "1 vrlo često", "jedan vrlo često"),
        (Slovenian, "1 hudo ranjen", "en hudo ranjen"),
        (Slovenian, "2 hudo ranjeni osebi", "dve hudo ranjeni osebi"),
        (Slovenian, "1 zelo velika hiša", "ena zelo velika hiša"),
        (Slovenian, "1 malo kasneje", "ena malo kasneje"),
    ]);
}

/// Behind a preposition a word in -u is the accusative of a feminine noun or the locative of
/// another one (ISSUES.md I-245).
#[test]
fn po_1_tabletu_is_the_accusative() {
    assert_marked(&[
        (Croatian, "po 1 tabletu", "po jednu tabletu"),
        (Serbian, "po 1 tabletu", "po jednu tabletu"),
        (Bosnian, "po 1 tabletu", "po jednu tabletu"),
        (Croatian, "u 1 šalicu", "u jednu šalicu"),
        (Serbian, "u 1 šalicu", "u jednu šalicu"),
        (Bosnian, "u 1 šalicu", "u jednu šalicu"),
        (Croatian, "po 1 jabuku", "po jednu jabuku"),
        (Serbian, "po 1 jabuku", "po jednu jabuku"),
        (Bosnian, "po 1 jabuku", "po jednu jabuku"),
        (Croatian, "po 21 kunu", "po dvadeset jednu kunu"),
        (Serbian, "po 21 kunu", "po dvadeset jednu kunu"),
        (Bosnian, "po 21 kunu", "po dvadeset jednu kunu"),
        (Croatian, "s 1 tabletom", "s jednom tabletom"),
        (Serbian, "s 1 tabletom", "s jednom tabletom"),
        (Bosnian, "s 1 tabletom", "s jednom tabletom"),
        (Croatian, "po 1 kap", "po jednu kap"),
        (Serbian, "po 1 kap", "po jednu kap"),
        (Bosnian, "po 1 kap", "po jednu kap"),
        (Croatian, "za 1 noć", "za jednu noć"),
        (Serbian, "za 1 noć", "za jednu noć"),
        (Bosnian, "za 1 noć", "za jednu noć"),
        (Croatian, "Imam 1 kćer", "Imam jednu kćer"),
        (Serbian, "Imam 1 kćer", "Imam jednu kćer"),
        (Bosnian, "Imam 1 kćer", "Imam jednu kćer"),
        (Croatian, "po 1 zadatku", "po jednom zadatku"),
        (Serbian, "po 1 zadatku", "po jednom zadatku"),
        (Bosnian, "po 1 zadatku", "po jednom zadatku"),
        (Croatian, "po 1 stanovniku", "po jednom stanovniku"),
        (Serbian, "po 1 stanovniku", "po jednom stanovniku"),
        (Bosnian, "po 1 stanovniku", "po jednom stanovniku"),
        (Croatian, "u 1 satu", "u jednom satu"),
        (Serbian, "u 1 satu", "u jednom satu"),
        (Bosnian, "u 1 satu", "u jednom satu"),
        (Croatian, "u 1 dućanu", "u jednom dućanu"),
        (Serbian, "u 1 dućanu", "u jednom dućanu"),
        (Bosnian, "u 1 dućanu", "u jednom dućanu"),
        (Croatian, "u 1 primjerku", "u jednom primjerku"),
        (Serbian, "u 1 primjerku", "u jednom primjerku"),
        (Bosnian, "u 1 primjerku", "u jednom primjerku"),
        (Croatian, "o 1 predmetu", "o jednom predmetu"),
        (Serbian, "o 1 predmetu", "o jednom predmetu"),
        (Bosnian, "o 1 predmetu", "o jednom predmetu"),
        (Croatian, "s 1 riječju", "s jednom riječju"),
        (Serbian, "s 1 riječju", "s jednom riječju"),
        (Bosnian, "s 1 riječju", "s jednom riječju"),
        (Croatian, "s 10 doza i 1 bočicu", "s deset doza i jednu bočicu"),
        (Serbian, "s 10 doza i 1 bočicu", "s deset doza i jednu bočicu"),
        (Bosnian, "s 10 doza i 1 bočicu", "s deset doza i jednu bočicu"),
        (Croatian, "U selu je živjela 121 obitelj", "U selu je živjela sto dvadeset jedna obitelj"),
        (Serbian, "U selu je živjela 121 obitelj", "U selu je živjela sto dvadeset jedna obitelj"),
        (Bosnian, "U selu je živjela 121 obitelj", "U selu je živjela sto dvadeset jedna obitelj"),
        (Slovenian, "za 1 noč", "za eno noč"),
    ]);
}

/// KM is the mark of Bosnia and Herzegovina, km the kilometre (ISSUES.md I-246).
#[test]
fn the_convertible_mark_is_feminine() {
    assert_marked(&[
        (Croatian, "cijena 2 KM", "cijena dvije KM"),
        (Serbian, "cijena 2 KM", "cijena dve KM"),
        (Bosnian, "cijena 2 KM", "cijena dvije KM"),
        (Croatian, "1 KM", "jedna KM"),
        (Serbian, "1 KM", "jedna KM"),
        (Bosnian, "1 KM", "jedna KM"),
        (Croatian, "102 KM", "sto dvije KM"),
        (Serbian, "102 KM", "sto dve KM"),
        (Bosnian, "102 KM", "sto dvije KM"),
        (Croatian, "1-2 KM", "jedna do dvije KM"),
        (Serbian, "1-2 KM", "jedna do dve KM"),
        (Bosnian, "1-2 KM", "jedna do dvije KM"),
        (Croatian, "za 1 KM", "za jednu KM"),
        (Serbian, "za 1 KM", "za jednu KM"),
        (Bosnian, "za 1 KM", "za jednu KM"),
        (Croatian, "od 1 KM", "od jedne KM"),
        (Serbian, "od 1 KM", "od jedne KM"),
        (Bosnian, "od 1 KM", "od jedne KM"),
        (Croatian, "5 KM", "pet KM"),
        (Serbian, "5 KM", "pet KM"),
        (Bosnian, "5 KM", "pet KM"),
        (Croatian, "2 km", "dva km"),
        (Serbian, "2 km", "dva km"),
        (Bosnian, "2 km", "dva km"),
        (Croatian, "Vožnja 2 KM/H", "Vožnja dva KM/H"),
        (Serbian, "Vožnja 2 KM/H", "Vožnja dva KM/H"),
        (Bosnian, "Vožnja 2 KM/H", "Vožnja dva KM/H"),
    ]);
}

/// Nouns in -est that are no feminine i-stems (ISSUES.md I-247).
#[test]
fn protest_is_masculine() {
    assert_marked(&[
        (Croatian, "5. protest radnika", "peti protest radnika"),
        (Serbian, "5. protest radnika", "peti protest radnika"),
        (Bosnian, "5. protest radnika", "peti protest radnika"),
        (Croatian, "Najavljen je 1 protest", "Najavljen je jedan protest"),
        (Serbian, "Najavljen je 1 protest", "Najavljen je jedan protest"),
        (Bosnian, "Najavljen je 1 protest", "Najavljen je jedan protest"),
        (Croatian, "1. kompost", "prvi kompost"),
        (Serbian, "1. kompost", "prvi kompost"),
        (Bosnian, "1. kompost", "prvi kompost"),
        (Croatian, "1 manifest", "jedan manifest"),
        (Serbian, "1 manifest", "jedan manifest"),
        (Bosnian, "1 manifest", "jedan manifest"),
        (Croatian, "1 filmfest", "jedan filmfest"),
        (Serbian, "1 filmfest", "jedan filmfest"),
        (Bosnian, "1 filmfest", "jedan filmfest"),
        (Croatian, "1 vijest", "jedna vijest"),
        (Serbian, "1 vijest", "jedna vijest"),
        (Bosnian, "1 vijest", "jedna vijest"),
        (Croatian, "1. vijest", "prva vijest"),
        (Serbian, "1. vijest", "prva vijest"),
        (Bosnian, "1. vijest", "prva vijest"),
        (Croatian, "1 kost", "jedna kost"),
        (Serbian, "1 kost", "jedna kost"),
        (Bosnian, "1 kost", "jedna kost"),
    ]);
}

/// Finale and polufinale are neuter, as in the newspapers (prvo, drugo, veliko: polufinale 123 times
/// to 10, finale about 100 to 1 in SETimes, WikiMatrix and Tilde MODEL of OPUS) and by the
/// maintainer's decision of 2026-12-29, though Školski rječnik has them masculine; the Slovenian
/// finale is masculine (SSKJ²; ISSUES.md I-248).
#[test]
fn the_gender_of_finals() {
    assert_marked(&[
        (Croatian, "1. polufinale", "prvo polufinale"),
        (Serbian, "1. polufinale", "prvo polufinale"),
        (Bosnian, "1. polufinale", "prvo polufinale"),
        (Croatian, "2. četvrtfinale", "drugo četvrtfinale"),
        (Serbian, "2. četvrtfinale", "drugo četvrtfinale"),
        (Bosnian, "2. četvrtfinale", "drugo četvrtfinale"),
        (Croatian, "1 polufinale", "jedno polufinale"),
        (Serbian, "1 polufinale", "jedno polufinale"),
        (Bosnian, "1 polufinale", "jedno polufinale"),
        (Croatian, "1. finale", "prvo finale"),
        (Serbian, "1. finale", "prvo finale"),
        (Bosnian, "1. finale", "prvo finale"),
        (Croatian, "Za 2. finale", "Za drugo finale"),
        (Serbian, "Za 2. finale", "Za drugo finale"),
        (Bosnian, "Za 2. finale", "Za drugo finale"),
        (Croatian, "U 1. finalu", "U prvom finalu"),
        (Serbian, "U 1. finalu", "U prvom finalu"),
        (Bosnian, "U 1. finalu", "U prvom finalu"),
        (Croatian, "1 finale", "jedno finale"),
        (Serbian, "1 finale", "jedno finale"),
        (Bosnian, "1 finale", "jedno finale"),
        (Croatian, "21 finale", "dvadeset jedno finale"),
        (Serbian, "21 finale", "dvadeset jedno finale"),
        (Bosnian, "21 finale", "dvadeset jedno finale"),
        (Slovenian, "1. polfinale", "prvi polfinale"),
        (Slovenian, "1. finale", "prvi finale"),
        (Slovenian, "1 finale", "en finale"),
        (Slovenian, "V 1. polfinalu", "V prvem polfinalu"),
    ]);
}

/// The nominatives of the r-stems, which look like other forms (ISSUES.md I-249).
#[test]
fn daughter_and_mother() {
    assert_marked(&[
        (Croatian, "1 sin i 1 kći", "jedan sin i jedna kći"),
        (Serbian, "1 sin i 1 kći", "jedan sin i jedna kći"),
        (Bosnian, "1 sin i 1 kći", "jedan sin i jedna kći"),
        (Croatian, "1. kći", "prva kći"),
        (Serbian, "1. kći", "prva kći"),
        (Bosnian, "1. kći", "prva kći"),
        (Croatian, "1 mati", "jedna mati"),
        (Serbian, "1 mati", "jedna mati"),
        (Bosnian, "1 mati", "jedna mati"),
        (Croatian, "2. mati", "druga mati"),
        (Serbian, "2. mati", "druga mati"),
        (Bosnian, "2. mati", "druga mati"),
        (Slovenian, "1 hči", "ena hči"),
        (Slovenian, "1. hči", "prva hči"),
        (Slovenian, "Imam 1 hčer", "Imam eno hčer"),
        (Slovenian, "1 mati", "ena mati"),
        (Slovenian, "1 oče", "en oče"),
        (Slovenian, "1. oče", "prvi oče"),
    ]);
}

/// A thousand takes no second joining vowel (ISSUES.md I-250).
#[test]
fn thousands_in_a_compound() {
    assert_marked(&[
        (Croatian, "1000-godišnja tradicija", "tisućugodišnja tradicija"),
        (Serbian, "1000-godišnja tradicija", "hiljadugodišnja tradicija"),
        (Bosnian, "1000-godišnja tradicija", "hiljadugodišnja tradicija"),
        (Croatian, "1000-godišnjica", "tisućugodišnjica"),
        (Serbian, "1000-godišnjica", "hiljadugodišnjica"),
        (Bosnian, "1000-godišnjica", "hiljadugodišnjica"),
        (Croatian, "2000-godišnji", "dvijetisućugodišnji"),
        (Serbian, "2000-godišnji", "dvehiljadugodišnji"),
        (Bosnian, "2000-godišnji", "dvijehiljadugodišnji"),
        (Croatian, "5000-godišnja", "pettisućugodišnja"),
        (Serbian, "5000-godišnja", "pethiljadugodišnja"),
        (Bosnian, "5000-godišnja", "pethiljadugodišnja"),
        (Croatian, "100-godišnja", "stogodišnja"),
        (Serbian, "100-godišnja", "stogodišnja"),
        (Bosnian, "100-godišnja", "stogodišnja"),
        (Slovenian, "1000-letnica", "tisočletnica"),
    ]);
}

/// An ending or the second part of a compound without the hyphen; a letter alone and a name of
/// the net are none (ISSUES.md I-251).
#[test]
fn endings_written_on_to_the_digits() {
    assert_marked(&[
        (Croatian, "90ih godina", "devedesetih godina"),
        (Serbian, "90ih godina", "devedesetih godina"),
        (Bosnian, "90ih godina", "devedesetih godina"),
        (Croatian, "20ak ljudi", "dvadesetak ljudi"),
        (Serbian, "20ak ljudi", "dvadesetak ljudi"),
        (Bosnian, "20ak ljudi", "dvadesetak ljudi"),
        (Croatian, "5tog juna", "petog juna"),
        (Serbian, "5tog juna", "petog juna"),
        (Bosnian, "5tog juna", "petog juna"),
        (Croatian, "7mi put", "sedmi put"),
        (Serbian, "7mi put", "sedmi put"),
        (Bosnian, "7mi put", "sedmi put"),
        (Croatian, "5ero djece", "petero djece"),
        (Serbian, "5ero djece", "petero djece"),
        (Bosnian, "5ero djece", "petero djece"),
        (Croatian, "2godišnji", "dvogodišnji"),
        (Serbian, "2godišnji", "dvogodišnji"),
        (Bosnian, "2godišnji", "dvogodišnji"),
        (Croatian, "2sobni stan", "dvosobni stan"),
        (Serbian, "2sobni stan", "dvosobni stan"),
        (Bosnian, "2sobni stan", "dvosobni stan"),
        (Croatian, "5a razred", "pet a razred"),
        (Serbian, "5a razred", "pet a razred"),
        (Bosnian, "5a razred", "pet a razred"),
        (Croatian, "2em", "dva em"),
        (Serbian, "2em", "dva em"),
        (Bosnian, "2em", "dva em"),
        (Croatian, "Portal 7dnevno.hr", "Portal sedam dnevno.hr"),
        (Serbian, "Portal 7dnevno.hr", "Portal sedam dnevno.hr"),
        (Bosnian, "Portal 7dnevno.hr", "Portal sedam dnevno.hr"),
        (Slovenian, "V 90ih letih", "V devetdesetih letih"),
        (Slovenian, "27letni moški", "sedemindvajsetletni moški"),
        (Slovenian, "2krat", "dvakrat"),
        (Slovenian, "7dnevni dopust", "sedemdnevni dopust"),
    ]);
}

/// 70%-tni is one word (ISSUES.md I-252).
#[test]
fn an_adjective_of_a_percent_sign() {
    assert_marked(&[
        (Croatian, "70%-tni alkohol", "sedamdesetopostotni alkohol"),
        (Serbian, "70%-tni alkohol", "sedamdesetoprocentni alkohol"),
        (Bosnian, "70%-tni alkohol", "sedamdesetopostotni alkohol"),
        (Croatian, "5 %-tna otopina", "petopostotna otopina"),
        (Serbian, "5 %-tna otopina", "petoprocentna otopina"),
        (Bosnian, "5 %-tna otopina", "petopostotna otopina"),
        (Croatian, "0,9%-tna otopina", "nula zarez devet postotna otopina"),
        (Serbian, "0,9%-tna otopina", "nula zarez devet procentna otopina"),
        (Bosnian, "0,9%-tna otopina", "nula zarez devet postotna otopina"),
        (Croatian, "5-10%-tna otopina", "petopostotna do desetopostotna otopina"),
        (Serbian, "5-10%-tna otopina", "petoprocentna do desetoprocentna otopina"),
        (Bosnian, "5-10%-tna otopina", "petopostotna do desetopostotna otopina"),
        (Croatian, "100%-tno", "stopostotno"),
        (Serbian, "100%-tno", "stoprocentno"),
        (Bosnian, "100%-tno", "stopostotno"),
        (Slovenian, "20%-ni popust", "dvajsetodstotni popust"),
        (Slovenian, "5 %-na raztopina", "petodstotna raztopina"),
        (Slovenian, "70%-en", "sedemdesetodstoten"),
        (Slovenian, "0,9 %-na raztopina", "nič celih devet odstotna raztopina"),
    ]);
}

/// Every word that begins a sentence has a capital, so before a noun that ordinals count it is no
/// name with a number (ISSUES.md I-253).
#[test]
fn a_roman_numeral_behind_the_first_word_of_a_sentence() {
    assert_marked(&[
        (Croatian, "Heroj II svetskog rata", "Heroj drugog svetskog rata"),
        (Serbian, "Heroj II svetskog rata", "Heroj drugog svetskog rata"),
        (Bosnian, "Heroj II svetskog rata", "Heroj drugog svetskog rata"),
        (Croatian, "Direktor III gimnazije", "Direktor treće gimnazije"),
        (Serbian, "Direktor III gimnazije", "Direktor treće gimnazije"),
        (Bosnian, "Direktor III gimnazije", "Direktor treće gimnazije"),
        (Croatian, "Učenik VIII razreda", "Učenik osmog razreda"),
        (Serbian, "Učenik VIII razreda", "Učenik osmog razreda"),
        (Bosnian, "Učenik VIII razreda", "Učenik osmog razreda"),
        (Croatian, "Klub II lige", "Klub druge lige"),
        (Serbian, "Klub II lige", "Klub druge lige"),
        (Bosnian, "Klub II lige", "Klub druge lige"),
        (Croatian, "Zadar II ima", "Zadar dva ima"),
        (Serbian, "Zadar II ima", "Zadar dva ima"),
        (Bosnian, "Zadar II ima", "Zadar dva ima"),
        (Croatian, "ERM II mehanizam", "ERM dva mehanizam"),
        (Serbian, "ERM II mehanizam", "ERM dva mehanizam"),
        (Bosnian, "ERM II mehanizam", "ERM dva mehanizam"),
        (Croatian, "Zadar II", "Zadar dva"),
        (Serbian, "Zadar II", "Zadar dva"),
        (Bosnian, "Zadar II", "Zadar dva"),
    ]);
}

/// What a ruler is called behind the number, without the end of a sentence (ISSUES.md I-254).
#[test]
fn the_bynames_of_rulers() {
    assert_marked(&[
        (Croatian, "Ivan IV. Grozni bio je car", "Ivan četvrti Grozni bio je car"),
        (Serbian, "Ivan IV. Grozni bio je car", "Ivan četvrti Grozni bio je car"),
        (Bosnian, "Ivan IV. Grozni bio je car", "Ivan četvrti Grozni bio je car"),
        (Croatian, "Ivana IV. Groznog", "Ivana četvrtog Groznog"),
        (Serbian, "Ivana IV. Groznog", "Ivana četvrtog Groznog"),
        (Bosnian, "Ivana IV. Groznog", "Ivana četvrtog Groznog"),
        (Croatian, "Sulejman I. Veličanstveni", "Sulejman prvi Veličanstveni"),
        (Serbian, "Sulejman I. Veličanstveni", "Sulejman prvi Veličanstveni"),
        (Bosnian, "Sulejman I. Veličanstveni", "Sulejman prvi Veličanstveni"),
        (Croatian, "Sulejmana I. Veličanstvenog", "Sulejmana prvog Veličanstvenog"),
        (Serbian, "Sulejmana I. Veličanstvenog", "Sulejmana prvog Veličanstvenog"),
        (Bosnian, "Sulejmana I. Veličanstvenog", "Sulejmana prvog Veličanstvenog"),
        (Croatian, "Tvrtko II. Tvrtković", "Tvrtko drugi Tvrtković"),
        (Serbian, "Tvrtko II. Tvrtković", "Tvrtko drugi Tvrtković"),
        (Bosnian, "Tvrtko II. Tvrtković", "Tvrtko drugi Tvrtković"),
        (Croatian, "Stjepan II. Tomašević", "Stjepan drugi Tomašević"),
        (Serbian, "Stjepan II. Tomašević", "Stjepan drugi Tomašević"),
        (Bosnian, "Stjepan II. Tomašević", "Stjepan drugi Tomašević"),
        (Slovenian, "Ivan IV. Grozni", "Ivan četrti Grozni"),
        (Slovenian, "Sulejman I. Veličastni", "Sulejman prvi Veličastni"),
    ]);
}

/// A comma between single digits looks back at the numbers before it, but not to the beginning
/// of a long line: 100 kB of them were read for six seconds (ISSUES.md I-236).
#[test]
fn a_long_line_of_decimals_is_read_at_once() {
    for language in [Croatian, Slovenian] {
        let line = "1,5 ".repeat(25_000);
        let start = std::time::Instant::now();
        assert!(numbers(language, &line).len() > line.len());
        assert!(start.elapsed().as_secs() < 3, "{language:?}: {:?}", start.elapsed());
    }
}

/// Three blanks stand between two items of a screen reader, a tab between two cells of a table:
/// nothing is counted, joined or declined over them (ISSUES.md I-268).
#[test]
fn numbers_of_two_items_are_two() {
    let plain = |language, text: &str| {
        let marks = ['\u{FDD0}', '\u{FDD1}', '\u{FDD2}'];
        numbers(language, text).replace(marks, "").split_whitespace().collect::<Vec<_>>().join(" ")
    };
    for (language, text, words) in [
        (Croatian, "stupac 2   350", "stupac dva tristo pedeset"),
        (Croatian, "Kruh\t2\t150 €", "Kruh dva sto pedeset eura"),
        (Croatian, "Kruh   2   150 €", "Kruh dva sto pedeset eura"),
        (Croatian, "Rezultat 1   poveznica", "Rezultat jedan poveznica"),
        (Croatian, "1.\tprvi zadatak", "jedan. prvi zadatak"),
        (Croatian, "poveznica   Članak 5.   poveznica   Članak 6.", "poveznica Članak peti. poveznica Članak šesti."),
        (Serbian, "kolona 2   350", "kolona dva trista pedeset"),
        (Slovenian, "stolpec 2   350", "stolpec dva tristo petdeset"),
        (Slovenian, "Program 1   gumb", "Program ena gumb"),
        // One blank: thousands, a counted noun
        (Croatian, "2 350 kuna", "dvije tisuće tristo pedeset kuna"),
        (Croatian, "1 poveznica", "jedna poveznica"),
    ] {
        assert_eq!(plain(language, text), words, "{language:?} {text}");
    }
}

/// The period of an abbreviation before a number is silent as with a blank (ISSUES.md I-258),
/// and a minus behind another sign is one (I-259).
#[test]
fn an_abbreviation_and_a_sign_are_glued_to_a_number() {
    for (text, spaced) in [
        ("br.5", "br. 5"),
        ("br.15", "br. 15"),
        ("str.7", "str. 7"),
        ("čl.5 zakona", "čl. 5 zakona"),
        ("r.br.5", "r.br. 5"),
        ("kč.br.123", "kč.br. 123"),
        ("čl.5.st.2.", "čl. 5. st. 2."),
    ] {
        let words = |text| numbers(Croatian, text).split_whitespace().collect::<Vec<_>>().join(" ");
        assert_eq!(words(text), words(spaced), "{text}");
    }
    assert_eq!(numbers(Slovenian, "št.5"), numbers(Slovenian, "št. 5"));
    // The numbers of a drawing
    assert!(!numbers(Croatian, "SK.19-ST.35").contains(". "));
    for (text, words) in [
        ("T=-5 °C", "T=minus pet stupnjeva Celzija"),
        ("x<-5", "x<minus pet"),
        ("(0,-1)", "(nula,minus jedan)"),
        ("5-3=2", "pet minus tri=dva"),
        ("datum=2025-12-29", "datum=dvadeset devetog \u{FDD0} dvanaestog \u{FDD0} dvije tisuće dvadeset pete"),
    ] {
        assert_eq!(numbers(Croatian, text), words, "{text}");
    }
    for text in ["2-3", "A-2", "T-2", "id=50-3", "1991-2000"] {
        assert!(!numbers(Croatian, text).contains("minus"), "{text}");
    }
}

/// The same readings in Croatian, Serbian and Bosnian, each with its own number words.
fn assert_marked_southern(cases: &[(&str, &str)]) {
    for language in SOUTHERN {
        for (text, expected) in cases {
            assert_marked(&[(language, text, &in_language(language, expected))]);
        }
    }
}

/// Clocks and programs write the day with a zero: 05. siječnja 2026. was nula pet. siječnja, the
/// end of a sentence behind the day (ISSUES.md I-276).
#[test]
fn a_day_with_a_zero_before_the_name_of_its_month() {
    assert_marked_southern(&[
        ("05. siječnja 2026.", "petog siječnja dvije tisuće dvadeset šeste."),
        ("ponedjeljak, 05. siječnja", "ponedjeljak, petog siječnja"),
        ("od 01. do 05. svibnja", "od prvog do petog svibnja"),
        ("01.-05. svibnja", "prvog do petog svibnja"),
        ("01., 02. i 03. svibnja", "prvog, drugog i trećeg svibnja"),
        ("05. SIJEČNJA 2026.", "petog siječnja dvije tisuće dvadeset šeste."),
        ("05. Maja 2024.", "petog maja dvije tisuće dvadeset četvrte."),
        ("05. januar 2026.", "peti januar dvije tisuće dvadeset šeste."),
        ("05. јануара 2026.", "petog јануара dvije tisuće dvadeset šeste."),
        // The zeros of anything else
        ("05. Maja Horvat", "nula pet. Maja Horvat"),
        ("05. mjesto", "nula pet. mjesto"),
        ("005. svibnja", "nula nula pet. svibnja"),
    ]);
    assert_marked(&[
        (Slovenian, "05. januarja 2026", "petega januarja dva tisoč šestindvajset"),
        (Slovenian, "od 01. do 05. januarja", "od prvega do petega januarja"),
        (Slovenian, "05. januar 2026", "peti januar dva tisoč šestindvajset"),
        (Slovenian, "05. mesto", "nič pet. mesto"),
    ]);
}

/// The year is the ordinal of "godine" behind the month in every case, as in the long dates of
/// Serbian and Bosnian, and behind a month as programs shorten it (ISSUES.md I-276).
#[test]
fn the_year_behind_a_month_in_every_case() {
    assert_marked_southern(&[
        ("29. decembar 2026.", "dvadeset deveti decembar dvije tisuće dvadeset šeste."),
        ("u srpnju 2024.", "u srpnju dvije tisuće dvadeset četvrte."),
        ("srpanj 2024", "srpanj dvije tisuće dvadeset četvrte"),
        ("u svibnju 2023. i 2024.", "u svibnju dvije tisuće dvadeset treće i dvije tisuće dvadeset četvrte."),
        // A number that counts what follows is no year
        ("u svibnju 1500 ljudi", "u svibnju tisuću petsto ljudi"),
    ]);
    assert_marked(&[
        (Croatian, "5. ožu 2026.", "petog ožu dvije tisuće dvadeset šeste."),
        (Croatian, "5. svi 2026.", "petog svi dvije tisuće dvadeset šeste."),
        (Croatian, "5. svi su došli", "pet svi su došli"),
        (Serbian, "5. dec 2026.", "peti dec dve hiljade dvadeset šeste."),
        (Bosnian, "5. dec 2026.", "peti dec dvije hiljade dvadeset šeste."),
        (
            Serbian,
            "(15. mart 1950. — 20. april 2020.)",
            "(petnaesti mart hiljadu devetsto pedesete. — dvadeseti april dve hiljade dvadesete.)",
        ),
        (Slovenian, "5. nov. 2026", "peti nov. dva tisoč šestindvajset"),
    ]);
}

/// The nouns in -u that are no accusative of a feminine one: u 1 trenu was u jednu trenu
/// (ISSUES.md I-277).
#[test]
fn one_before_a_masculine_or_neuter_noun_in_u() {
    assert_southern(&[
        ("u 1 trenu", "u jednom trenu"),
        ("na 1 dlanu", "na jednom dlanu"),
        ("u 1 kinu", "u jednom kinu"),
        ("u 1 podzemlju", "u jednom podzemlju"),
        ("na 1 dobitku", "na jednom dobitku"),
        ("u 1 gemu", "u jednom gemu"),
        ("na 1 stranu", "na jednu stranu"),
        ("u 1 zemlju", "u jednu zemlju"),
        ("u 1 bitku", "u jednu bitku"),
        ("po 1 tabletu", "po jednu tabletu"),
        ("Popij 1 juhu", "Popij jednu juhu"),
    ]);
    assert_marked(&[
        (Croatian, "u 1 minutu", "u jednu minutu"),
        (Serbian, "u 1 minutu", "u jednom minutu"),
        (Serbian, "na 1 minutu", "na jednu minutu"),
        (Croatian, "na 1 posjetu", "na jednom posjetu"),
        (Bosnian, "na 1 posjetu", "na jednu posjetu"),
        (Serbian, "1 teritorija", "jedna teritorija"),
        (Croatian, "naziv 1 teritorija", "naziv jednog teritorija"),
    ]);
}

/// The gender of the noun and the word before the number show the case of an ordinal: Počinje 1.
/// faza was prvog faza, na 3. poziciju trećem poziciju, na 2. listi dva listi (ISSUES.md I-278).
#[test]
fn an_ordinal_agrees_with_the_gender_of_its_noun() {
    assert_southern(&[
        ("Počinje 1. faza", "Počinje prva faza"),
        ("postala je 28. članica", "postala je dvadeset osma članica"),
        ("Rezultat 3. članka", "Rezultat trećeg članka"),
        ("Nakon 2. svj. rata", "Nakon drugog svj. rata"),
        ("za 1. predsjednika", "za prvog predsjednika"),
        ("za 1. mjesta", "za prva mjesta"),
        ("na 3. poziciju", "na treću poziciju"),
        ("u 2. rundu", "u drugu rundu"),
        ("na 2. mjestu", "na drugom mjestu"),
        ("u svom 2. mandatu", "u svom drugom mandatu"),
        ("njegovom 5. djetetu", "njegovom petom djetetu"),
        ("na svojoj 3. sjednici", "na svojoj trećoj sjednici"),
        ("u svojoj tek 4. kolumni", "u svojoj tek četvrtoj kolumni"),
        ("pripada 2. generaciji", "pripada drugoj generaciji"),
        ("na 2. listi", "na drugoj listi"),
        ("na 1. cesti", "na prvoj cesti"),
        ("na 1. radni dan", "na prvi radni dan"),
        ("na 2. žuti karton", "na drugi žuti karton"),
        ("za 1. pomoć", "za prvu pomoć"),
        ("svoju 1. pripovijest", "svoju prvu pripovijest"),
        ("prva i 1. stvar", "prva i prva stvar"),
        ("proglašen je 1. igračem", "proglašen je prvim igračem"),
        ("između 13. i 20. stupnjem", "između trinaestim i dvadesetim stupnjem"),
        ("u 1. velikom gradu", "u prvom velikom gradu"),
        ("s 1. brzinom", "s prvom brzinom"),
        ("s 3. riječju", "s trećom riječju"),
        ("1. izvješće", "prvo izvješće"),
        ("2. nivo", "drugi nivo"),
        ("1. kino", "prvo kino"),
        ("1. intervju", "prvi intervju"),
        ("na 1. derbi", "na prvi derbi"),
    ]);
    // The year and the ordinal of another phrase
    assert_marked(&[(
        Croatian,
        "Između 1. kvartala 2011. i 1. kvartala 2012. rastao je.",
        "Između prvog kvartala dvije tisuće jedanaeste i prvog kvartala dvije tisuće dvanaeste rastao je.",
    )]);
}

/// The Slovenian side: v 1. letošnjem četrtletju was prvi letošnjem, končuje se 1. faza was
/// prvega faza, 1. naslov prvih naslov (ISSUES.md I-278).
#[test]
fn a_slovenian_ordinal_agrees_with_its_noun() {
    assert_slovenian(&[
        ("v 1. letošnjem četrtletju", "v prvem letošnjem četrtletju"),
        ("ob 90. rojstnem dnevu", "ob devetdesetem rojstnem dnevu"),
        ("z nekdanjim 1. možem banke", "z nekdanjim prvim možem banke"),
        ("s 1. generalnim direktorjem", "s prvim generalnim direktorjem"),
        ("izbruhnila je 2. svetovna vojna", "izbruhnila je druga svetovna vojna"),
        ("Leta 1914 izbruhne 1. svetovna vojna", "Leta tisoč devetsto štirinajst izbruhne prva svetovna vojna"),
        ("se končuje 1. faza", "se končuje prva faza"),
        ("postala 1. ženska", "postala prva ženska"),
        ("začetek 2. dela", "začetek drugega dela"),
        ("pojdi na 3. stran", "pojdi na tretjo stran"),
        ("na 3. strani", "na tretji strani"),
        ("Izberite 2. možnost", "Izberite drugo možnost"),
        ("tečaj 1. pomoči", "tečaj prve pomoči"),
        ("za 1. odločitev", "za prvo odločitev"),
        ("1. odločitev", "prva odločitev"),
        ("1. uspeh", "prvi uspeh"),
        ("1. naslov", "prvi naslov"),
        ("1. dom", "prvi dom"),
        ("1. sistem", "prvi sistem"),
        ("sodišči 1. stopnje", "sodišči prve stopnje"),
        ("1. življenje", "prvo življenje"),
        ("za 1. tri mesece", "za prve tri mesece"),
        ("v 1. ustavi", "v prvi ustavi"),
        ("1. ustavi avto", "ena. ustavi avto"),
    ]);
}

/// The dashes of typography end a word as the hyphen does: lipnja–31 was one word and no month
/// (ISSUES.md I-279).
#[test]
fn a_dash_written_on_to_a_word_ends_it() {
    assert_marked_southern(&[
        ("1. lipnja–31. kolovoza", "prvog lipnja – trideset prvog kolovoza"),
        ("od 1. lipnja–31. kolovoza", "od prvog lipnja do trideset prvog kolovoza"),
        ("od 1. lipnja – 31. kolovoza", "od prvog lipnja do trideset prvog kolovoza"),
        ("1. lipnja-31. kolovoza", "prvog lipnja – trideset prvog kolovoza"),
        ("6 mjeseci–2 godine", "šest mjeseci – dvije godine"),
        ("Ponedjeljak–petak 8.00-16.00", "Ponedjeljak–petak osam ¦ nula nula do šesnaest ¦ nula nula"),
        ("pon–pet: 08-16", "pon–pet: osam do šesnaest"),
        // Not two parts of a sentence, nor a name
        ("Kašnjenje od 5 minuta - 2 boda", "Kašnjenje od pet minuta - dva boda"),
        ("A–2", "A– dva"),
    ]);
    assert_marked(&[
        (Slovenian, "od 1. junija–31. avgusta", "od prvega junija do enaintridesetega avgusta"),
        (Slovenian, "6 mesecev–2 leti", "šest mesecev – dve leti"),
    ]);
}

/// An adjective shows the case of 1, and so does the instrumental without a preposition: u 1
/// velikoj sobi was u jedan velikoj sobi, 1 klikom jedan klikom (ISSUES.md I-280).
#[test]
fn one_before_an_adjective_or_an_instrumental() {
    assert_southern(&[
        ("u 1 velikoj sobi", "u jednoj velikoj sobi"),
        ("na 1 drugom uređaju", "na jednom drugom uređaju"),
        ("od 1 velikog stola", "od jednog velikog stola"),
        ("s 1 dobrom prijateljicom", "s jednom dobrom prijateljicom"),
        ("s 1 dobrim prijateljem", "s jednim dobrim prijateljem"),
        ("s 1 brzinom", "s jednom brzinom"),
        ("Kupite 1 klikom", "Kupite jednim klikom"),
        ("Drži 1 rukom", "Drži jednom rukom"),
        ("veličina 1 segmenta", "veličina jednog segmenta"),
        ("Niti 1 manžeta", "Niti jedna manžeta"),
        ("u 1 novi sustav", "u jedan novi sustav"),
        ("1 prijedlog", "jedan prijedlog"),
        ("na 1 broj", "na jedan broj"),
        ("1 biolog", "jedan biolog"),
        ("1 sistem", "jedan sistem"),
        ("1 izvješće", "jedno izvješće"),
        ("1 nivo", "jedan nivo"),
        ("1 kino", "jedno kino"),
        ("1 intervju", "jedan intervju"),
        ("1 update", "jedan update"),
    ]);
}

/// What stands between the number and what it counts: an adverb, an abbreviation, the first
/// part of a compound; and a text of capitals (ISSUES.md I-280).
#[test]
fn what_is_counted_behind_an_adverb_an_abbreviation_and_a_hyphen() {
    assert_southern(&[
        ("1 veoma dobra osoba", "jedna veoma dobra osoba"),
        ("2 ručno dodane datoteke", "dvije ručno dodane datoteke"),
        ("1 potpuno nov stan", "jedan potpuno nov stan"),
        ("1 malo jače", "jedan malo jače"),
        ("2 e-poruke", "dvije e-poruke"),
        ("1 web-stranica", "jedna web-stranica"),
        ("1. e-poruka", "prva e-poruka"),
        ("3. glazbeno-scenski recital", "treći glazbeno-scenski recital"),
        ("2 SMS poruke", "dvije SMS poruke"),
        ("1 PDF datoteka", "jedna PDF datoteka"),
        ("2 web stranice", "dvije web stranice"),
        ("2 GB memorije", "dva GB memorije"),
        ("1 MS Word dokument", "jedan MS Word dokument"),
        ("32 ms", "trideset dvije ms"),
        ("2 CD-a", "dva CD-a"),
        ("2 on-line tečaja", "dva on-line tečaja"),
        ("POGINULE 2 OSOBE", "POGINULE dvije OSOBE"),
        ("U 1 ZIMSKOJ NOĆI", "U jednoj ZIMSKOJ NOĆI"),
        ("2 GB MEMORIJE", "dva GB MEMORIJE"),
        ("2 КМ", "dvije КМ"),
        ("2 КМ ОД ГРАДА", "dva КМ ОД ГРАДА"),
        ("100tinjak ljudi", "stotinjak ljudi"),
    ]);
    assert_slovenian(&[
        ("1 e-sporočilo", "eno e-sporočilo"),
        ("1 zelo lep dan", "en zelo lep dan"),
        ("2 ročno dodani datoteki", "dve ročno dodani datoteki"),
        ("2 OSEBI UMRLI", "dve OSEBI UMRLI"),
    ]);
}

/// A name, a document's number, a chain and a product are no ranges, and the zero of an hour is
/// not read before the word of time (ISSUES.md I-280).
#[test]
fn names_chains_products_and_hours() {
    assert_marked_southern(&[
        ("Core i7-8700", "Core i sedam-osam tisuća sedamsto"),
        ("Zapisnik 12-2023", "Zapisnik dvanaest-dvije tisuće dvadeset tri"),
        ("Formacija 4-2-3-1", "Formacija četiri-dva-tri-jedan"),
        ("1-0-1", "jedan-nula-jedan"),
        ("2-3 dana", "dva do tri dana"),
        ("2-3-dnevni", "dvodnevni do trodnevni"),
        ("50-100 kuna", "pedeset do sto kuna"),
        ("[a-z0-9]", "[a-z nula do devet]"),
        ("20x30x40 cm", "dvadeset puta trideset puta četrdeset cm"),
        ("Radi od 08 do 16 sati", "Radi od osam do šesnaest sati"),
        ("u 08 h", "u osam h"),
        ("8 h 05 min", "osam h nula pet min"),
        (
            "Radno vrijeme: 8.00 - 12.00 i 13.00 - 16.00",
            "Radno vrijeme: osam ¦ nula nula do dvanaest ¦ nula nula i trinaest ¦ nula nula do šesnaest ¦ nula nula",
        ),
        ("≈20 EUR", "≈ dvadeset eura"),
        ("1 000 000 000 000 000", "bilijarda"),
    ]);
    assert_marked(&[
        (Slovenian, "Zapisnik 12-2023", "Zapisnik dvanajst-dva tisoč triindvajset"),
        (Slovenian, "20x30x40 cm", "dvajsetkrat tridesetkrat štirideset cm"),
        (Slovenian, "ob 08. uri", "ob osmi uri"),
    ]);
}

/// The preposition before an adjective governs the number too: v zadnjih 5 letih was pet; the
/// genitive plurals of dan and of what has no other such form (ISSUES.md I-280).
#[test]
fn a_slovenian_number_in_an_oblique_case() {
    assert_slovenian(&[
        ("v zadnjih 5 letih", "v zadnjih petih letih"),
        ("v vseh 24 sodelujočih državah", "v vseh štiriindvajsetih sodelujočih državah"),
        ("pred zadnjimi 3 leti", "pred zadnjimi tremi leti"),
        ("prvih 5 dni", "prvih pet dni"),
        ("za zadnjih 5 let", "za zadnjih pet let"),
        ("na rekordnih 640 bazičnih točk", "na rekordnih šeststo štirideset bazičnih točk"),
        ("ob 25 milijonih evrov", "ob petindvajsetih milijonih evrov"),
        ("s prejšnjih 40 na 20", "s prejšnjih štirideset na dvajset"),
        ("do 3 dni", "do treh dni"),
        ("od 3 do 5 dni", "od treh do petih dni"),
        ("Brisanje 3 datotek", "Brisanje treh datotek"),
        ("z 2 novima modeloma", "z dvema novima modeloma"),
        ("v 1 novem oknu", "v enem novem oknu"),
        ("z 1 novim oknom", "z enim novim oknom"),
        ("od 1 novega okna", "od enega novega okna"),
        ("1 kolega", "en kolega"),
    ]);
}

/// The digit of an earlier number is no sign of a telephone: Od 5 000 do 10 000 kuna was deset
/// nula nula nula (ISSUES.md I-303).
#[test]
fn thousands_behind_another_number() {
    assert_southern(&[
        ("Od 5 000 do 10 000 kuna", "Od pet tisuća do deset tisuća kuna"),
        ("Pad s 15 000 na 12 000", "Pad s petnaest tisuća na dvanaest tisuća"),
        ("Između 500 i 1 000 kuna", "Između petsto i tisuću kuna"),
        ("+10 000 ljudi", "+deset tisuća ljudi"),
        ("2 100-gramska paketa", "dva stogramska paketa"),
    ]);
    assert_slovenian(&[
        ("Od 5 000 do 10 000 evrov", "Od pet tisoč do deset tisoč evrov"),
        ("Med 500 in 1 000 ljudi", "Med petsto in tisoč ljudi"),
    ]);
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        assert!(numbers(language, "+385 123 456 789").contains(','), "{language:?}");
    }
}

/// A Cyrillic capital says no more than a Latin one, and stands before the letters of a
/// designation as one (ISSUES.md I-304, I-280).
#[test]
fn a_cyrillic_capital_before_a_number() {
    for language in SOUTHERN {
        for (text, expected) in [
            ("У Београду 10 000 људи", "У Београду deset tisuća људи"),
            ("У Загребу 2 особе", "У Загребу dvije особе"),
            ("а Ана 1 књигу", "а Ана jednu књигу"),
            ("Марко је 3. по реду", "Марко је treći по реду"),
            ("ДОЛАЗИМ У 5", "ДОЛАЗИМ У pet"),
        ] {
            assert_marked(&[(language, text, &in_language(language, expected))]);
        }
        for text in ["А1", "Пут А1", "К2"] {
            assert!(numbers(language, text).contains(LETTER_CODE_MARK), "{language:?} {text}");
        }
    }
    assert_marked(&[
        (Serbian, "почетком 19. ст.", "почетком devetnaestog stoleća."),
        (Serbian, "у 19. ст.", "у devetnaestom stoleću."),
        (Bosnian, "почетком 19. ст.", "почетком devetnaestog stoljeća."),
    ]);
}

/// A quotation mark, a bullet and a dash open a sentence as its beginning does (ISSUES.md I-305).
#[test]
fn a_mark_that_opens_a_sentence_before_a_number() {
    assert_slovenian(&[
        ("»Imam 10 000 evrov.«", "»Imam deset tisoč evrov.«"),
        ("»V 2 dneh bo konec.«", "»V dveh dneh bo konec.«"),
        ("• Dodaj 2 žlici", "• Dodaj dve žlici"),
        ("– Dodaj 2 žlici", "– Dodaj dve žlici"),
        ("„Imam 1 hčer“", "„Imam eno hčer“"),
        ("(Imam 2 hčeri)", "(Imam dve hčeri)"),
        ("Imam Pentium 2 doma", "Imam Pentium dva doma"),
        ("iz &KDE 2 ali", "iz &KDE dva ali"),
    ]);
    assert_southern(&[
        ("• Pripremi 1-2 šalice", "• Pripremi jednu do dvije šalice"),
        ("„Pripremi 1-2 šalice“", "„Pripremi jednu do dvije šalice“"),
        ("• Ima 1-2 greške", "• Ima jedna do dvije greške"),
        ("„Učenici 3, 4. i 5. razreda“", "„Učenici trećeg, četvrtog i petog razreda“"),
    ]);
}

/// A colon without a digit behind it is that of the sentence (ISSUES.md I-306).
#[test]
fn a_colon_right_behind_a_number() {
    assert_marked_southern(&[
        ("bilo ih je 10.000: 6.000 žena", "bilo ih je deset tisuća: šest tisuća žena"),
        ("Cijena 20 EUR: niska", "Cijena dvadeset eura: niska"),
        ("€20: niska", "dvadeset eura: niska"),
        ("Raspon 1,5–2,5: mali", "Raspon jedan zarez pet do dva zarez pet: mali"),
        ("Sastanak u 14.45: dvorana 3", "Sastanak u četrnaest ¦ četrdeset pet: dvorana tri"),
        ("Stanje 10 000: dobro", "Stanje deset tisuća: dobro"),
        ("7. listopada 2026: početak", "sedmog listopada dvije tisuće dvadeset šeste: početak"),
        ("1:500", "jedan:petsto"),
        ("10:30", "deset ¦ trideset"),
    ]);
    assert_marked(&[
        (Slovenian, "Ob 8.30: zajtrk", "Ob osmih ¦ trideset: zajtrk"),
        (Slovenian, "Bilo jih je 10.000: 6.000 žensk", "Bilo jih je deset tisoč: šest tisoč žensk"),
    ]);
    for language in [Croatian, Serbian, Bosnian, Slovenian] {
        assert!(numbers(language, "091 234 5678: Ivan").contains(','), "{language:?}");
    }
}

/// A date behind the name of a pope or a king is none of his number (ISSUES.md I-307).
#[test]
fn a_date_behind_the_name_of_a_ruler() {
    assert_marked_southern(&[
        (
            "Papa Franjo 21.4.2025. preminuo je",
            "Papa Franjo dvadeset prvog ¦ četvrtog ¦ dvije tisuće dvadeset pete preminuo je",
        ),
        ("Papa Ivan Pavao 2. pisao je", "Papa Ivan Pavao drugi pisao je"),
    ]);
}

/// A number with its thousands and its decimals in brackets or before a unit is the number it is
/// without them, in Slovenian too (ISSUES.md I-308).
#[test]
fn slovenian_grouped_decimals_in_brackets_and_before_a_unit() {
    assert_slovenian(&[
        ("(1.234,56)", "(tisoč dvesto štiriintrideset celih šestinpetdeset)"),
        ("(-1.234,56)", "(minus tisoč dvesto štiriintrideset celih šestinpetdeset)"),
        ("1.234,56kg", "tisoč dvesto štiriintrideset celih šestinpetdeset kg"),
        ("(1.234,56 EUR)", "minus tisoč dvesto štiriintrideset celih šestinpetdeset evra"),
    ]);
    assert_southern(&[("(1.234,56)", "(tisuću dvjesto trideset četiri zarez pedeset šest)")]);
}

/// Only the first of many zeros can begin an hour or a day (ISSUES.md I-276, I-280).
#[test]
fn a_long_row_of_zeros_is_read_at_once() {
    let zeros = "0".repeat(200_000);
    for language in [Croatian, Slovenian] {
        let start = std::time::Instant::now();
        assert!(!numbers(language, &zeros).is_empty());
        assert!(start.elapsed().as_secs() < 3, "{language:?}: {:?}", start.elapsed());
    }
}

/// A line of Windows ends as any other does, before its carriage return.
#[test]
fn slovenian_lines_that_end_with_a_carriage_return() {
    for text in ["Pridi ob 5", "Imam 2", "Datoteka št. 2.", "Imam 1", "Pogrešam 5.", "Naloga 2"] {
        let (unix, windows) = (format!("{text}\nKonec"), format!("{text}\r\nKonec"));
        assert_eq!(numbers(Slovenian, &windows).replace('\r', ""), numbers(Slovenian, &unix), "{text}");
    }
}

/// What the lists of I-276, I-278, I-280, I-303 and I-306 had wrong and the rules before them right.
#[test]
fn nouns_labels_and_adverbs_that_the_agreement_leaves_alone() {
    assert_southern(&[
        ("zapovjednik 3. bataljuna", "zapovjednik trećeg bataljuna"),
        ("zastupnici 9. saziva", "zastupnici devetog saziva"),
        ("na 3. kolosijeku", "na trećem kolosijeku"),
        ("u 2. bojni", "u drugoj bojni"),
        ("zapovijeda 2. bojnom", "zapovijeda drugom bojnom"),
        ("s 2. isparivačem količinu", "s drugim isparivačem količinu"),
        ("umro 10. muharema", "umro desetog muharema"),
        ("objavljeno 20. sječnja 2018.", "objavljeno dvadesetog sječnja dvije tisuće osamnaest."),
        ("5. sijecnja 2020.", "petog sijecnja dvije tisuće dvadesete."),
        ("18. maj 1964. godina", "osamnaesti maj tisuću devetsto šezdeset četvrta godina"),
        ("u ožujku 2007 godine", "u ožujku dvije tisuće sedme godine"),
        ("Plata u junu 1200 KM", "Plata u junu tisuću dvjesto KM"),
        ("protiv broja 1 svjetskog tenisa", "protiv broja jedan svjetskog tenisa"),
        ("Članka 21 kaznenog zakona", "Članka dvadeset jedan kaznenog zakona"),
        ("Greška 21 prilikom prijave", "Greška dvadeset jedan prilikom prijave"),
        ("Pronađena 1 poznata mreža", "Pronađena jedna poznata mreža"),
        ("1 SMS košta 10 kuna", "jedan SMS košta deset kuna"),
        ("1 video tjedno", "jedan video tjedno"),
        ("1 audio staza", "jedna audio staza"),
        ("2 video igre", "dvije video igre"),
        ("1 online usluga", "jedna online usluga"),
        ("1 online tečaj", "jedan online tečaj"),
        ("s 1 žumanjkom", "s jednim žumanjkom"),
        ("na 1 listi", "na jednoj listi"),
        ("Do 15. pošaljite zahtjev", "Do petnaestog pošaljite zahtjev"),
        ("1. pošaljite zahtjev", "jedan. pošaljite zahtjev"),
        ("više od 30 godina - 1984. godine", "više od trideset godina - tisuću devetsto osamdeset četvrte godine"),
        ("u trajanju od 7 dana - 5 dana prije", "u trajanju od sedam dana - pet dana prije"),
        ("od 5 dana - 7 dana", "od pet dana do sedam dana"),
        ("KORAK 2 ODABERITE", "KORAK dva ODABERITE"),
        ("1 SLO ROGELJ", "jedan SLO ROGELJ"),
    ]);
    assert_slovenian(&[
        ("v 1 sistemu", "v enem sistemu"),
        ("iz odstavka 1 tega člena", "iz odstavka ena tega člena"),
        ("Igralec 2 nima kart", "Igralec dva nima kart"),
        ("Imam 2 doma", "Imam dva doma"),
        ("2 sistema", "dva sistema"),
        ("Half-Life 2 je igra", "Half-Life dva je igra"),
        ("2. bataljon 506. polka", "drugi bataljon petsto šestega polka"),
        ("po 35 tednih dvojčkov", "po petintridesetih tednih dvojčkov"),
        ("dne 5. okrobra 2020", "dne petega okrobra dva tisoč dvajset"),
        ("Do 15. pošljite vlogo", "Do petnajstega pošljite vlogo"),
    ]);
}

/// br. before a number is broj, in the case of its preposition (the maintainer's decision of
/// 2026-12-29, ISSUES.md I-332).
#[test]
fn br_before_a_number_is_broj() {
    for (text, expected) in [
        ("Ulica Ivana Horvata br. 5", "Ulica Ivana Horvata broj pet"),
        ("Br. 5 je naš", "Broj pet je naš"),
        ("BR. 5", "BROJ pet"),
        ("u br. 5", "u broju pet"),
        ("pod br. 5", "pod brojem pet"),
        ("od br. 5 do br. 10", "od broja pet do broja deset"),
        ("između br. 5 i br. 10", "između broja pet i broja deset"),
        ("Živi na br. 5.", "Živi na broju pet."),
        ("Nazovite na br. 112.", "Nazovite na broj sto dvanaest."),
        ("r. br. 5", "redni broj pet"),
        ("pod r.br. 5", "pod rednim brojem pet"),
        ("kč.br. 123", "kč. broj sto dvadeset tri"),
        ("br.5", "broj pet"),
        ("(br. 7)", "(broj sedam)"),
        // What a screen reader makes of br.5 and r.br.5
        ("Ulica br 5", "Ulica broj pet"),
        ("r br 5", "redni broj pet"),
        ("BR 52", "BR\u{fdd1} pedeset dva"),
        ("бр. 5", "broj pet"),
        // Before a word, and where it is no abbreviation
        ("br. stanovnika", "br. stanovnika"),
        ("HR-BR. 5", "HR-BR. pet"),
    ] {
        for language in [Croatian, Serbian, Bosnian] {
            assert_eq!(numbers(language, text).replace("  ", " "), expected, "{language:?} {text}");
        }
    }
    assert_slovenian(&[("br. 5", "br. pet")]);
}

/// str. is stranica with a number, in Serbian strana, in the case and the number that the words
/// around it show (the maintainer's answers of 2026-12-30, I-348).
#[test]
fn a_page_is_written_out() {
    for (text, expected) in [
        ("Otvori str. 7.", "Otvori stranicu sedam."),
        ("str. 7, Str. 7, STR. 7", "stranica sedam, Stranica sedam, STRANICA sedam"),
        ("str.7 i str 8", "stranica sedam i stranica osam"),
        ("(str. 45)", "(stranica četrdeset pet)"),
        ("стр. 7", "stranica sedam"),
        // The case is that of the verb, the preposition or the noun before it
        ("Pročitao sam str. 7.", "Pročitao sam stranicu sedam."),
        ("Otvorite i str. 7.", "Otvorite i stranicu sedam."),
        ("Usp. str. 5", "Usp. stranicu pet"),
        ("Otvorena je str. 7.", "Otvorena je stranica sedam."),
        ("Nema str. 7.", "Nema stranice sedam."),
        ("Na dnu str. 7", "Na dnu stranice sedam"),
        ("na sljedećoj str. 7", "na sljedećoj stranici sedam"),
        ("na trenutnoj str. 7", "na trenutnoj stranici sedam"),
        ("Otvori cijelu str. 7.", "Otvori cijelu stranicu sedam."),
        ("pred str. 7, za str. 8", "pred stranicom sedam, za stranicu osam"),
        ("Slika je na str. 7.", "Slika je na stranici sedam."),
        ("Idi na str. 7.", "Idi na stranicu sedam."),
        ("Kopiraj str. 3 na str. 5.", "Kopiraj stranicu tri na stranicu pet."),
        ("Tekst sa str. 9, s str. 9", "Tekst sa stranice devet, sa stranice devet"),
        ("Usporedi sa str. 9", "Usporedi sa stranicom devet"),
        // More than one page
        ("str. 45-50, na str. 5–7", "stranice četrdeset pet do pedeset, na stranicama pet do sedam"),
        ("na str. 5 i 7", "na stranicama pet i sedam"),
        ("na str. 5 i str. 7", "na stranici pet i stranici sedam"),
        ("str. 5, 7 i 9", "stranice pet, sedam i devet"),
        ("od str. 5 do 7, od str. 5 do str. 7", "od stranice pet do sedam, od stranice pet do stranice sedam"),
        ("između str. 5 i 7", "između stranica pet i sedam"),
        ("Otvori str. 5 i 7. poglavlje.", "Otvori stranicu pet i sedmo poglavlje."),
        ("str. 7-2", "stranica sedam-dva"),
        // Pages that are counted, and in their order
        ("Knjiga ima 48 str. Nova je.", "Knjiga ima četrdeset osam stranica. Nova je."),
        ("Knjiga ima 21 str.", "Knjiga ima dvadeset jednu stranicu."),
        ("U knjizi ima 21 str.", "U knjizi ima dvadeset jedna stranica."),
        ("Pročitaj 3 str. dnevno.", "Pročitaj tri stranice dnevno."),
        ("(48 str)", "(četrdeset osam stranica)"),
        ("5-10 str.", "pet do deset stranica."),
        ("Idi na 7. str.", "Idi na sedmu stranicu."),
        ("na 12. i 13. str.", "na dvanaestoj i trinaestoj stranici."),
        ("sv. 3. str. 45", "sv. tri, stranica četrdeset pet"),
        ("u br. 5, str. 7", "u broju pet, stranica sedam"),
        // No page
        ("str. suradnik 5", "str. suradnik pet"),
        ("A-str. 5", "A-str. pet"),
    ] {
        for language in [Croatian, Bosnian] {
            assert_eq!(numbers(language, text).replace("  ", " "), expected, "{language:?} {text}");
        }
        let expected = expected.replace("tranic", "tran").replace("STRANIC", "STRAN");
        assert_eq!(numbers(Serbian, text).replace("  ", " "), expected, "Serbian {text}");
    }
    assert_eq!(numbers(Croatian, "Knjiga ima 240 str."), "Knjiga ima dvjesto četrdeset stranica.");
    assert_eq!(numbers(Serbian, "Knjiga ima 240 str."), "Knjiga ima dvesta četrdeset strana.");
    assert_eq!(numbers(Serbian, "na 22 str."), "na dvadeset dve strane.");
}

/// The academic titles are written out, in the case and the gender that the sentence and the
/// name show (I-332).
#[test]
fn an_academic_title_is_written_out() {
    for (text, expected) in [
        ("prof. dr. sc. Ana Horvat", "profesorica doktorica znanosti Ana Horvat"),
        ("dr.sc. Ivan Horvat", "doktor znanosti Ivan Horvat"),
        // (a screen reader drops the period between two letters)
        ("dr sc. Ivan Horvat", "doktor znanosti Ivan Horvat"),
        ("dr sc Ana Horvat", "doktorica znanosti Ana Horvat"),
        ("Ana Horvat, dipl ing.", "Ana Horvat, diplomirana inženjerka."),
        ("Dr. sc. Marko Kovač", "Doktor znanosti Marko Kovač"),
        ("DR. SC. ANA HORVAT", "DOKTORICA ZNANOSTI ANA HORVAT"),
        ("dr. sc. Ana Marija Horvat", "doktorica znanosti Ana Marija Horvat"),
        ("s dr. sc. Anom Horvat", "s doktoricom znanosti Anom Horvat"),
        ("s dr. sc. Ivanom Horvatom", "s doktorom znanosti Ivanom Horvatom"),
        ("kod dr. sc. Ivana Horvata", "kod doktora znanosti Ivana Horvata"),
        ("knjiga dr. sc. Ivana Horvata", "knjiga doktora znanosti Ivana Horvata"),
        ("mr. sc. Ivana Horvat", "magistra znanosti Ivana Horvat"),
        ("s mr. sc. Lukom Horvatom", "s magistrom znanosti Lukom Horvatom"),
        ("dipl. ing. Ante Kovač", "diplomirani inženjer Ante Kovač"),
        ("za dipl. ing. Ivana Horvata", "za diplomiranog inženjera Ivana Horvata"),
        ("Ana Horvat, dipl.ing. građevine", "Ana Horvat, diplomirana inženjerka građevine"),
        ("Ivan Horvat, dipl. inž.", "Ivan Horvat, diplomirani inženjer."),
        ("Ivan Horvat, dr. med. Radi ovdje.", "Ivan Horvat, doktor medicine. Radi ovdje."),
        ("Ana Horvat, dr. med. dent., govori", "Ana Horvat, doktorica dentalne medicine, govori"),
        ("Ana Horvat, dipl. iur., i drugi", "Ana Horvat, diplomirana pravnica, i drugi"),
        ("Odgovara Milan Mazalin, dr. med.", "Odgovara Milan Mazalin, doktor medicine."),
        ("Maja Ceković, dr. med.", "Maja Ceković, doktorica medicine."),
        ("prof. dr. sc. Biserka Belicza", "profesorica doktorica znanosti Biserka Belicza"),
        ("dr. sc. Dimitrije Kovač", "doktor znanosti Dimitrije Kovač"),
        ("mišljenje dr. sc. Marije Horvat", "mišljenje doktorice znanosti Marije Horvat"),
        ("dr. sc. Jean Claude Lejosne", "doktor znanosti Jean Claude Lejosne"),
        ("mr. sc. Evaine Le Calve", "magistar znanosti Evaine Le Calve"),
        ("mišljenje dr. sc. Ivane Horvat", "mišljenje doktorice znanosti Ivane Horvat"),
        ("Ivanki Horvat, dr. sc.", "Ivanki Horvat, doktorici znanosti."),
        ("On je dr. sc. i profesor", "On je doktor znanosti i profesor"),
        ("др. сц. Ана Хорват", "doktorica znanosti Ана Хорват"),
        ("Ana Kos, dr. sc. Ivan Horvat", "Ana Kos, doktor znanosti Ivan Horvat"),
        ("dipl. učiteljica", "dipl. učiteljica"),
    ] {
        assert_eq!(numbers(Croatian, text), expected, "{text}");
    }
    for (text, serbian, bosnian) in [
        ("dr. sc. Ana Horvat", "doktorka nauka Ana Horvat", "doktorica nauka Ana Horvat"),
        ("s mr. sc. Ivanom Horvatom", "s magistrom nauka Ivanom Horvatom", "s magistrom nauka Ivanom Horvatom"),
        (
            "s dipl. oec. Ivanom Horvatom",
            "s diplomiranim ekonomistom Ivanom Horvatom",
            "s diplomiranim ekonomistom Ivanom Horvatom",
        ),
        (
            "za dipl. oec. Anu Horvat",
            "za diplomiranu ekonomistkinju Anu Horvat",
            "za diplomiranu ekonomisticu Anu Horvat",
        ),
        (
            "Ivan Horvat, dipl. oec., govori",
            "Ivan Horvat, diplomirani ekonomista, govori",
            "Ivan Horvat, diplomirani ekonomist, govori",
        ),
    ] {
        assert_eq!(numbers(Serbian, text), serbian, "{text}");
        assert_eq!(numbers(Bosnian, text), bosnian, "{text}");
    }
    assert_slovenian(&[("dr. sc. Ana", "dr. sc. Ana")]);
}

/// A title or a form of address before a name is written out in the gender and the case that
/// the name and the words before it show, and stays where no name follows (I-336).
#[test]
fn a_title_before_a_name_is_written_out() {
    for (text, expected) in [
        ("dr. Horvat", "doktor Horvat"),
        ("Razgovarao sam s dr. Horvatom", "Razgovarao sam s doktorom Horvatom"),
        ("dr. Ana Horvat", "doktorica Ana Horvat"),
        ("kod dr. Ane Horvat", "kod doktorice Ane Horvat"),
        ("Vidim dr. Anu Horvat", "Vidim doktoricu Anu Horvat"),
        ("dr. Sarah Kos", "doktorica Sarah Kos"),
        ("Otkriće dr. Vučića", "Otkriće doktora Vučića"),
        ("Ulica dr. F. Tuđmana", "Ulica doktora F. Tuđmana"),
        ("U Ulici dr. Franje Tuđmana", "U Ulici doktora Franje Tuđmana"),
        ("Dr. House", "Doktor House"),
        ("DR. HORVAT", "DOKTOR HORVAT"),
        ("dr Marković", "doktor Marković"),
        ("Idem kod dr.", "Idem kod doktora."),
        ("prof. dr. Ana Kos", "profesorica doktorica Ana Kos"),
        ("izv. prof. dr. sc. Ivan Kos", "izvanredni profesor doktor znanosti Ivan Kos"),
        ("s prof. Kosom", "s profesorom Kosom"),
        ("Ana Kos, prof. Radi u školi.", "Ana Kos, profesorica. Radi u školi."),
        ("Ivan Kos, prof. hrvatskoga jezika", "Ivan Kos, profesor hrvatskoga jezika"),
        ("doc. Olge Kos", "docentice Olge Kos"),
        ("akad. Ivo Andrić", "akademik Ivo Andrić"),
        ("ing. Horvat i inž. Marija Kos", "inženjer Horvat i inženjerka Marija Kos"),
        ("mr. Kristian Morović", "magistar Kristian Morović"),
        ("gđa Horvat, gđa. Kos", "gospođa Horvat, gospođa Kos"),
        ("s gđom Horvat i gđicom Kos", "s gospođom Horvat i gospođicom Kos"),
        ("g-đa Kos i g-din Horvat", "gospođa Kos i gospodin Horvat"),
        ("g. Horvat i s g. Horvatom", "gospodin Horvat i s gospodinom Horvatom"),
        ("g. i gđa Horvat", "gospodin i gospođa Horvat"),
        ("gosp. Ana Kos", "gospođa Ana Kos"),
        ("mons. Vilima Grbca", "monsinjora Vilima Grbca"),
        ("vlč. Ivana Hrena", "velečasnog Ivana Hrena"),
        ("pok. Marija", "pokojna Marija"),
        ("sv. Marko i sv. Ana", "sveti Marko i sveta Ana"),
        ("crkva sv. Marka", "crkva svetog Marka"),
        ("crkva sv. Terezije", "crkva svete Terezije"),
        ("regata sv. Duje", "regata svetog Duje"),
        ("crkva sv. Petra i Pavla", "crkva svetih Petra i Pavla"),
        ("u Sv. Nedelji", "u Svetoj Nedelji"),
        ("sv. misa i sv. Pismo", "sveta misa i sveto Pismo"),
        // The period behind a name ends the sentence: the next one's first word is no name
        ("Kod prof. Kosa. Ana je tu.", "Kod profesora Kosa. Ana je tu."),
        ("dr. Kos i dr. Horvat", "doktor Kos i doktor Horvat"),
        ("Ivan i dr. Horvat", "Ivan i doktor Horvat"),
        // No name, or no title
        ("akad. god.", "akad. god."),
        ("akad. slikar", "akad. slikar"),
        ("G. Orwell", "G. Orwell"),
        ("5 g. Šećera", "pet g. Šećera"),
        ("Mr. Bean", "Mr. Bean"),
        ("DR Kongo", "DR Kongo"),
        ("izvještaj.doc Ivan", "izvještaj.doc Ivan"),
    ] {
        assert_eq!(numbers(Croatian, text).replace(DOT_LEADER, "."), expected, "{text}");
    }
    for (text, serbian, bosnian) in [
        ("prof. dr Ana Kos", "profesorka doktorka Ana Kos", "profesorica doktorica Ana Kos"),
        ("red. prof. Ivan Kos", "redovni profesor Ivan Kos", "redovni profesor Ivan Kos"),
        ("др Петар Петровић", "doktor Петар Петровић", "doktor Петар Петровић"),
        ("гђа Кос, проф. Ана Кос", "gospođa Кос, profesorka Ана Кос", "gospođa Кос, profesorica Ана Кос"),
    ] {
        assert_eq!(numbers(Serbian, text), serbian, "{text}");
        assert_eq!(numbers(Bosnian, text), bosnian, "{text}");
    }
}

/// Slovenian does the same (the tester, 2026-12-30: yes, but mind the context, I-340). A woman's
/// surname does not decline, a man's does.
#[test]
fn a_slovenian_title_is_written_out_as_the_name_and_the_words_around_it_show() {
    for (text, expected) in [
        ("Dr. Novak je povedal, da pride.", "Doktor Novak je povedal, da pride."),
        ("Dr. Novak je povedala, da pride.", "Doktorica Novak je povedala, da pride."),
        ("Prihajata dr. Ana Kos in dr. Marko Kos.", "Prihajata doktorica Ana Kos in doktor Marko Kos."),
        ("Govorim z dr. Novak.", "Govorim z doktorico Novak."),
        ("Govorim z dr. Novakom.", "Govorim z doktorjem Novakom."),
        ("pri dr. Novaku in pri dr. Novak", "pri doktorju Novaku in pri doktorici Novak"),
        ("Dr. Kosova pride", "Doktorica Kosova pride"),
        ("dr. Petra Novak", "doktorica Petra Novak"),
        ("predlog dr. Petra Novaka", "predlog doktorja Petra Novaka"),
        ("predlog dr. Petre Novak", "predlog doktorice Petre Novak"),
        ("Dr. Luka Kos in knjiga dr. Luke Kosa", "Doktor Luka Kos in knjiga doktorja Luke Kosa"),
        ("po mnenju prof. dr. Jožeta Kosa", "po mnenju profesorja doktorja Jožeta Kosa"),
        ("izr. prof. dr. Ana Kos", "izredna profesorica doktorica Ana Kos"),
        ("mag. Petru Kosu in mag. Ani Kos", "magistru Petru Kosu in magistrici Ani Kos"),
        ("pri ministrici dr. Kos", "pri ministrici doktorici Kos"),
        ("Hvala dr. Novak!", "Hvala doktorici Novak!"),
        ("DR. NOVAK", "DOKTOR NOVAK"),
        ("Ana Kos, dr. med.", "Ana Kos, doktorica medicine."),
        ("Peter Kos, dr. dent. med., dela", "Peter Kos, doktor dentalne medicine, dela"),
        ("Spoštovani g. Kos in ga. Kos", "Spoštovani gospod Kos in gospa Kos"),
        ("za g. Kosa, pri ga. Kos", "za gospoda Kosa, pri gospe Kos"),
        ("pesem gdč. Ane Kos", "pesem gospodične Ane Kos"),
        ("Sv. Jurij in cerkev sv. Jurija", "Sveti Jurij in cerkev svetega Jurija"),
        ("cerkev sv. Ane, pri Sv. Juriju", "cerkev svete Ane, pri Svetem Juriju"),
        ("na Sv. Višarjah in na Sv. Višarjih", "na Sv. Višarjah in na Svetih Višarjih"),
        ("sv. pismo, po sv. maši", "sveto pismo, po sveti maši"),
        ("praznik Sv. treh kraljev", "praznik Svetih treh kraljev"),
        // The pronoun, a gram, a name's letter, a guest, no name
        ("Videl sem ga. Novak je odšel.", "Videl sem ga. Novak je odšel."),
        ("5 g. Sladkor", "pet g. Sladkor"),
        ("G. Orwell", "G. Orwell"),
        ("Janez Kos k. g. Peter", "Janez Kos k. g. Peter"),
        ("poročilo.doc Ivan", "poročilo.doc Ivan"),
        ("prof. slovenščine", "prof. slovenščine"),
        ("Prim. Novak", "Prim. Novak"),
    ] {
        assert_eq!(numbers(Slovenian, text).replace(DOT_LEADER, "."), expected, "{text}");
    }
}

/// The abbreviations that have one reading are said in full wherever they stand (I-336).
#[test]
fn an_abbreviation_of_one_reading_is_written_out() {
    for (text, expected) in [
        ("npr. jabuke", "na primjer jabuke"),
        ("Npr. jabuke (npr., kruške)", "Na primjer jabuke (na primjer, kruške)"),
        ("jabuke, kruške itd. Danas je lijepo.", "jabuke, kruške i tako dalje. Danas je lijepo."),
        ("jabuke itd., kruške", "jabuke i tako dalje, kruške"),
        // (the period NVDA has dropped before a comma)
        ("jabuke itd , kruške", "jabuke i tako dalje , kruške"),
        ("jabuke itd.", "jabuke i tako dalje."),
        ("tj. kruh, odn. voda", "to jest kruh, odnosno voda"),
        ("knjige i sl. na polici", "knjige i slično na polici"),
        ("knjige i dr. na polici", "knjige i drugo na polici"),
        ("Ivan Horvat i dr. dolaze", "Ivan Horvat i drugi dolaze"),
        ("djela Milhauda, Prokofjeva i dr.", "djela Milhauda, Prokofjeva i drugih."),
        ("prije cca 2 godine", "prije cirka dvije godine"),
        // Names and parts of others
        ("NPR", "NPR"),
        ("www.npr.org", "www.npr.org"),
        ("itd-a", "itd-a"),
        ("ITD", "ITD"),
        ("sl. 5", "sl. pet"),
        ("tzv. doktor", "tzv. doktor"),
    ] {
        assert_eq!(numbers(Croatian, text).replace(DOT_LEADER, "."), expected, "{text}");
    }
    assert_eq!(numbers(Serbian, "npr. ovo, нпр. то"), "na primer ovo, na primer то");
    assert_eq!(numbers(Bosnian, "npr. ovo"), "na primjer ovo");
    assert_slovenian(&[
        ("npr. to, itd.", "na primer to, in tako dalje."),
        ("Kupi kruh itd. Potem pridi.", "Kupi kruh in tako dalje. Potem pridi."),
        ("jutri, tj. v petek, oz. v soboto", "jutri, to je v petek, oziroma v soboto"),
        ("glasba ipd., kruh itn. in voda", "glasba in podobno, kruh in tako naprej in voda"),
        ("Novak, Kos idr. so prišli", "Novak, Kos in drugi so prišli"),
        // so-called, in the form of the word behind it
        ("t. i. zeleni davek", "tako imenovani zeleni davek"),
        ("o t. i. slabi banki in t.i. sistemu", "o tako imenovani slabi banki in tako imenovanemu sistemu"),
        ("uvedba t. i. zelenega davka", "uvedba tako imenovanega zelenega davka"),
        ("s t. i. pametnimi telefoni", "s tako imenovanimi pametnimi telefoni"),
        ("NPR in OZ", "NPR in OZ"),
        ("J. T. I. Novak", "J. T. I. Novak"),
    ]);
}

/// Slovenian št. and str. are said in full with a number, in the case that the words before them
/// show (the maintainer's answer of 2026-12-30, I-346).
#[test]
fn a_slovenian_number_and_page_are_written_out() {
    assert_slovenian(&[
        ("Glej št. 5 na str. 7.", "Glej številko pet na strani sedem."),
        ("Hiša št. 12, v hiši št. 12", "Hiša številka dvanajst, v hiši številka dvanajst"),
        ("Pišemo s št. 5, v št. 3 revije.", "Pišemo s številko pet, v številki tri revije."),
        ("Uradni list RS, št. 7, str. 60", "Uradni list RS, številka sedem, stran šestdeset"),
        ("št.5 in ŠT. 5", "številka pet in ŠTEVILKA pet"),
        ("pod zaporedno št. 3", "pod zaporedno številko tri"),
        ("pod zap. št. 11", "pod zap. številko enajst"),
        // A telephone number is called and stands on a page
        ("Tel. št.: 112", "Telefonska številka: sto dvanajst"),
        ("Pokličite na tel. št. 112.", "Pokličite na telefonsko številko sto dvanajst."),
        ("Pojdi na str. 7. Slika je na str. 7.", "Pojdi na stran sedem. Slika je na strani sedem."),
        ("pred str. 7, do str. 21", "pred stranjo sedem, do strani enaindvajset"),
        ("Besedilo s str. 9", "Besedilo s strani devet"),
        ("na str. 5–7, str. 5–7", "na straneh pet do sedem, strani pet do sedem"),
        ("na str. 5 in 7", "na straneh pet in sedem"),
        ("Knjiga ima 240 str.", "Knjiga ima dvesto štirideset strani."),
        ("(73 str.)", "(triinsedemdeset strani)"),
        // Our era, and no number
        ("Št. prebivalcev raste.", "Št. prebivalcev raste."),
        ("str. zdravnik", "str. zdravnik"),
        ("pr. n. št.", "pr. n. št."),
        ("leta 44 pr. n. št. 3 možje", "leta štiriinštirideset pr. n. št. trije možje"),
    ]);
}

/// So does Slovenian 1 in pol, whose gender and case the noun and the word before it show: en in
/// pol metra, traja eno in pol ure (I-338; a decision until the tester has heard it).
#[test]
fn slovenian_one_and_a_half_agrees_with_its_noun() {
    assert_slovenian(&[
        ("1 in pol metra", "en in pol metra"),
        ("Cena je 1 in pol evra.", "Cena je en in pol evra."),
        ("1 in pol kg", "en in pol kg"),
        ("1 in pol ure", "ena in pol ure"),
        ("Traja 1 in pol ure.", "Traja eno in pol ure."),
        ("Čakal je 1 in pol ure.", "Čakal je eno in pol ure."),
        ("pred 1 in pol ure", "pred eno in pol ure"),
        ("okoli 1 in pol tone", "okoli ene in pol tone"),
        ("v 1 in pol uri", "v eni in pol uri"),
        ("Star je 1 in pol leta.", "Star je eno in pol leta."),
        ("do 1 in pol metra", "do enega in pol metra"),
        ("z 1 in pol litra", "z enim in pol litra"),
        // Nothing is halved
        ("Čaka 1 in pol.", "Čaka ena in pol."),
        ("1 in 2", "ena in dve"),
    ]);
}

/// Slovenian 2 in pol agrees with what is halved: dva in pol metra (the tester's answer of
/// 2026-12-29, ISSUES.md I-329).
#[test]
fn slovenian_two_and_a_half_agrees_with_its_noun() {
    assert_slovenian(&[
        ("Dolg je 2 in pol metra.", "Dolg je dva in pol metra."),
        ("2 in pol odstotka", "dva in pol odstotka"),
        ("2 in pol kg", "dva in pol kg"),
        ("2 in pol ure", "dve in pol ure"),
        ("2 in pol leta", "dve in pol leta"),
        ("po 2 in pol letih", "po dveh in pol letih"),
        ("v 2 in pol urah", "v dveh in pol urah"),
        ("do 2 in pol metra", "do dveh in pol metra"),
        ("2 in 3", "dve in tri"),
    ]);
}
