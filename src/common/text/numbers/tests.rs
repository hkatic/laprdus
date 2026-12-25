//! Direct number-normalization regressions.

use super::NumberReader;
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
            ("1 finale", "jedan finale"),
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
        ("5 - 3 = 2", "pet - tri = dva", &range("pet", "tri = dva")),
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
    assert_eq!(n.convert_numbers("Gledam utrku F1 na HRT2"), format!("Gledam utrku{item}F{CODE} jedan na HRT dva"));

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
/// Slovenian symbol table as a one dot leader is a period again; a dot
/// leader anywhere else is left (the number converter writes it between
/// words).
#[test]
fn a_one_dot_leader_between_digits_is_a_period() {
    use super::restore_carried_points as restore;
    let c = super::DOT_LEADER;
    for (carried, written) in [
        (format!("18{c}11{c}2026"), "18.11.2026".to_owned()),
        (format!("Rojen je 18{c}11{c}2026 v Ljubljani."), "Rojen je 18.11.2026 v Ljubljani.".to_owned()),
        (format!("3{c}14"), "3.14".to_owned()),
        (format!("192{c}168{c}1{c}1"), "192.168.1.1".to_owned()),
        (format!("ob 8{c}30"), "ob 8.30".to_owned()),
        (format!("1{c}5{c}"), format!("1.5{c}")),
    ] {
        assert_eq!(restore(&carried), written, "{carried}");
    }
    for text in [format!("{c}5"), format!("3{c} 4"), format!("a{c}5"), format!("tri{c}četrnaest"), "3.14".into()] {
        assert_eq!(restore(&text), text);
    }
    assert!(matches!(restore("18.11.2026"), std::borrow::Cow::Borrowed(_)));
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
            ("za 1-5 gostiju", "za jedan do pet gostiju".to_owned()),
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
            ("tisućite", "hiljadite"),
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
    assert_eq!(numbers(Croatian, "u članku 1244. stoji"), "u članku tisuću dvjesto četrdeset četiri stoji");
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
