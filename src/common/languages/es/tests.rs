//! Tests of the Spanish front end: text to sounds, syllables and stress.
//!
//! The expectations are those of the sources named in the modules; the IPA is
//! the inspection notation of `phones::ipa()`: `β̞ ð̞ ɣ̞` the approximants, `.`
//! between syllables, `ˈ` the stress, `ˌ` the first stress of -mente.

use super::numerals::{self, Form};
use super::{inspect, lexicon, text, words};
use crate::language::Language;
use crate::text::Punctuation;
use crate::text::numbers::NumberReader;

/// The sounds of every clause of a text, without the marks of voice.
fn said(text: &str) -> String {
    inspect(text).iter().filter_map(|line| line.split('\t').nth(1)).collect::<Vec<_>>().join(" ")
}

fn kinds(text: &str) -> Vec<String> {
    inspect(text).iter().filter_map(|line| line.split('\t').nth(2)).map(str::to_owned).collect()
}

fn check(cases: &[(&str, &str)]) {
    let wrong: Vec<String> = cases
        .iter()
        .map(|&(text, sounds)| (text, sounds, said(text)))
        .filter(|(_, sounds, got)| format!("[{sounds}]") != *got)
        .map(|(text, sounds, got)| format!("{text}: {got}, not [{sounds}]"))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

fn check_numbers(cases: &[(&str, &str)]) {
    let reader = NumberReader::new(Language::Spanish);
    let wrong: Vec<String> = cases
        .iter()
        .map(|&(text, words)| (text, words, reader.convert_numbers(text)))
        .filter(|(_, words, got)| words != got)
        .map(|(text, words, got)| format!("{text}: {got}, not {words}"))
        .collect();
    assert!(wrong.is_empty(), "\n{}", wrong.join("\n"));
}

#[test]
fn the_words_of_the_request() {
    check(&[
        ("pero", "ˈpe.ɾo"), // the conjunction said alone is stressed
        ("perro", "ˈpe.ro"),
        ("caro", "ˈka.ɾo"),
        ("carro", "ˈka.ro"),
        // seseo, yeísmo, b = v: the same sounds
        ("caza", "ˈka.sa"),
        ("casa", "ˈka.sa"),
        ("calló", "ka.ˈʝo"),
        ("cayó", "ka.ˈʝo"),
        ("vino", "ˈbi.no"),
        ("bino", "ˈbi.no"),
        ("niño", "ˈni.ɲo"),
        ("guitarra", "ɡi.ˈt̪a.ra"),
        ("vergüenza", "beɾ.ˈɣ̞wen.sa"),
        ("queso", "ˈke.so"),
        ("gente", "ˈxen̪.t̪e"),
        ("jefe", "ˈxe.fe"),
        ("huevo", "ˈwe.β̞o"),
        ("país", "pa.ˈis"),
        ("aire", "ˈaj.ɾe"),
        ("río", "ˈri.o"),
        ("rió", "ˈrjo"),
        ("camión", "ka.ˈmjon"),
        ("joven", "ˈxo.β̞en"),
        ("canciones", "kan.ˈsjo.nes"),
        ("robots", "ro.ˈβ̞ot̪s"),
        ("muy", "ˈmuj"),
        ("rápidamente", "ˌra.pi.ð̞a.ˈmen̪.t̪e"),
        ("dímelo", "ˈd̪i.me.lo"),
        ("dándoselo", "ˈd̪an̪.d̪o.se.lo"),
    ]);
}

#[test]
fn b_d_g_across_words() {
    check(&[
        ("un vaso", "ˈum ˈba.so"),
        ("la vaca", "la ˈβ̞a.ka"),
        ("un dado", "ˈun̪ ˈd̪a.ð̞o"),
        ("cada día", "ˈka.ð̞a ˈð̞i.a"),
        ("un gato", "ˈuŋ ˈɡa.t̪o"),
        ("mi gato", "mi ˈɣ̞a.t̪o"),
        ("el dedo", "el ˈd̪e.ð̞o"),
        ("el gato", "el ˈɣ̞a.t̪o"),
        ("las dos", "las ˈð̞os"),
        ("un yate", "ˈunʲ ˈɟʝa.t̪e"),
        ("mi yate", "mi ˈʝa.t̪e"),
        ("un huevo", "ˈuŋ ˈwe.β̞o"),
        ("un chico", "ˈunʲ ˈtʃi.ko"),
        ("un faro", "ˈuɱ ˈfa.ɾo"),
    ]);
}

#[test]
fn letters_the_spelling_reads_in_two_ways() {
    check(&[
        ("guerra", "ˈɡe.ra"),
        ("pingüino", "piŋ.ˈɡwi.no"),
        ("agua", "ˈa.ɣ̞wa"),
        ("quien", "ˈkjen"),
        ("examen", "ek.ˈsa.men"),
        ("excelente", "ek.se.ˈlen̪.t̪e"),
        ("xilófono", "si.ˈlo.fo.no"),
        ("exacto", "e.ˈsak.t̪o"),
        // -ng of other languages: DPD "parquin", "campin"
        ("parking", "ˈpaɾ.kin"),
        ("camping", "ˈkam.pin"),
        ("rankings", "ˈraŋ.kins"),
        ("México", "ˈme.xi.ko"),
        ("Oaxaca", "o.a.ˈxa.ka"),
        ("Texas", "ˈt̪e.xas"),
        ("escena", "e.ˈse.na"),
        ("psicología", "si.ko.lo.ˈxi.a"),
        ("gnomo", "ˈno.mo"),
        ("istmo", "ˈis.mo"),
        ("pizza", "ˈpit̪.sa"),
        ("honra", "ˈon.ra"),
        ("Israel", "is.ra.ˈel"),
        ("alrededor", "al.re.ð̞e.ˈð̞oɾ"),
        ("subrayar", "suβ̞.ra.ˈʝaɾ"),
        ("sobre", "ˈso.β̞ɾe"),
        ("hielo", "ˈɟʝe.lo"),
        ("deshielo", "d̪es.ˈʝe.lo"),
        ("deshuesar", "d̪es.we.ˈsaɾ"),
        ("ahuecar", "a.we.ˈkaɾ"),
        ("chihuahua", "tʃi.ˈwa.wa"),
        ("inhumano", "i.nu.ˈma.no"),
        ("alcohol", "al.ko.ˈol"),
        ("rey", "ˈrej"),
        ("reyes", "ˈre.ʝes"),
        ("whisky", "ˈwis.ki"),
        ("Wagner", "baɣ̞.ˈneɾ"),
        ("molotov", "mo.lo.ˈt̪of"),
        ("llave", "ˈɟʝa.β̞e"),
        ("D'Ángelo", "ˈd̪aŋ.xe.lo"),
    ]);
}

#[test]
fn diphthongs_hiatuses_and_stress() {
    check(&[
        ("causa", "ˈkaw.sa"),
        ("baúl", "ba.ˈul"),
        ("reír", "re.ˈiɾ"),
        ("cuídense", "ˈkwi.ð̞en.se"),
        ("veintiún", "bejn̪.ˈt̪jun"),
        ("chiita", "tʃi.ˈi.t̪a"),
        ("poseer", "po.se.ˈeɾ"),
        ("paranoia", "pa.ɾa.ˈno.ja"),
        ("enviáis", "em.ˈbjajs"),
        ("averigüéis", "a.β̞e.ɾi.ˈɣ̞wejs"),
        ("buey", "ˈbwej"),
        ("Uruguay", "u.ɾu.ˈɣ̞waj"),
        ("ciudad", "sju.ˈð̞að̞"),
        ("viuda", "ˈbju.ð̞a"),
        ("guion", "ˈɡjon"),
        ("ahumar", "aw.ˈmaɾ"),
        ("búho", "ˈbu.o"),
        ("aéreo", "a.ˈe.ɾe.o"),
        ("atleta", "a.ˈt̪le.t̪a"),
        ("instrumento", "ins.t̪ɾu.ˈmen̪.t̪o"),
        ("obstáculo", "oβ̞s.ˈt̪a.ku.lo"),
        // the same letters, the stress alone tells them apart
        ("término", "ˈt̪eɾ.mi.no"),
        ("termino", "t̪eɾ.ˈmi.no"),
        ("terminó", "t̪eɾ.mi.ˈno"),
        ("virrey", "bi.ˈrej"),
        ("reloj", "re.ˈlox"),
        ("bíceps", "ˈbi.seps"),
        ("tictacs", "t̪ik.ˈt̪aks"),
        ("felizmente", "fe.ˌlis.ˈmen̪.t̪e"),
        ("solamente", "ˌso.la.ˈmen̪.t̪e"),
        ("comente", "ko.ˈmen̪.t̪e"),
        ("demente", "d̪e.ˈmen̪.t̪e"),
        ("dámelo", "ˈd̪a.me.lo"),
        ("dígaselo", "ˈd̪i.ɣ̞a.se.lo"),
        ("vámonos", "ˈba.mo.nos"),
        ("escribirte", "es.kɾi.ˈβ̞iɾ.t̪e"),
    ]);
}

#[test]
fn unstressed_words_and_those_the_accent_tells_apart() {
    check(&[
        ("tú y tu casa", "ˈt̪u i t̪u ˈka.sa"),
        ("el té que te di", "el ˈt̪e ke t̪e ˈð̞i"),
        ("sé que se va", "ˈse ke se ˈβ̞a"),
        ("dile que sí", "ˈd̪i.le ke ˈsi"),
        ("tres mil", "t̪ɾes ˈmil"),
        ("Buenos Aires", "bwe.nos ˈaj.ɾes"),
        // last or alone, an unstressed word has its stress
        ("que", "ˈke"),
        ("no sé para qué", "ˈno ˈse pa.ɾa ˈke"),
    ]);
}

#[test]
fn abbreviations_acronyms_and_letters() {
    check(&[
        ("la ONU", "la ˈo.nu"),
        ("el IVA", "el ˈi.β̞a"),
        ("el FBI", "el ˈe.fe ˈβ̞e ˈi"),
        ("el PDF", "el ˈpe ˈð̞e ˈe.fe"),
        ("la UE", "la ˈu ˈe"),
        ("www", "ˈd̪o.β̞le ˈu ˈð̞o.β̞le ˈu ˈð̞o.β̞le ˈu"),
        ("NO VA", "ˈno ˈβ̞a"),
        ("la letra o", "la ˈle.t̪ɾa ˈo"),
        ("vitamina C", "bi.t̪a.ˈmi.na ˈse"),
        ("Y", "ˈɟʝe"),
        ("A17", "ˈa ð̞je.si.ˈsje.t̪e"),
    ]);
    assert_eq!(text::rewrite("El Sr. Pérez y la Dra. Ruiz"), "El señor Pérez y la doctora Ruiz");
    assert_eq!(text::rewrite("pan, leche, etc. Luego"), "pan, leche, etcétera. Luego");
    assert_eq!(text::rewrite("vive en EE. UU. desde"), "vive en Estados Unidos desde");
    assert_eq!(text::rewrite("pág. 5, n.º 7, pág. final"), "página 5, número 7, pág. final");
    assert_eq!(text::rewrite("Hola!¿Qué tal?¡Bien!"), "Hola! ¿Qué tal? ¡Bien!");
}

#[test]
fn composed_and_combining_letters_are_the_same() {
    for (composed, combining) in [
        ("camión", "camio\u{301}n"),
        ("niño", "nin\u{303}o"),
        ("vergüenza", "vergu\u{308}enza"),
        ("ÉL Y LA Ñ", "E\u{301}L Y LA N\u{303}"),
        ("¿Cómo está?", "¿Co\u{301}mo esta\u{301}?"),
    ] {
        assert_eq!(text::normalize(combining), composed);
        assert_eq!(inspect(combining), inspect(composed));
    }
    // A mark of no Spanish letter is left out, a soft hyphen too
    assert_eq!(text::normalize("ca\u{AD}sa\u{323}"), "casa");
}

#[test]
fn punctuation_alone_changes_the_kind_of_the_clause() {
    assert_eq!(kinds("Vienes mañana."), ["Statement"]);
    assert_eq!(kinds("¿Vienes mañana?"), ["YesNoQuestion"]);
    assert_eq!(kinds("Vienes mañana?"), ["YesNoQuestion"]);
    // The opening sign is enough where a host takes the closing one away
    assert_eq!(kinds("¿Vienes mañana"), ["YesNoQuestion"]);
    assert_eq!(kinds("¡Vienes mañana!"), ["Exclamation"]);
    assert_eq!(kinds("Vienes mañana, Juan."), ["Continuation", "Statement"]);
    assert_eq!(said("¿Vienes mañana?"), said("Vienes mañana."));
    // A question word asks at the head of the question, after unstressed
    // words alone
    assert_eq!(kinds("¿Cómo está Rafael?"), ["WhQuestion"]);
    assert_eq!(kinds("¿De dónde eres?"), ["WhQuestion"]);
    assert_eq!(kinds("¿Sabes qué hora es?"), ["YesNoQuestion"]);
    assert_eq!(kinds("¿Como está Rafael?"), ["YesNoQuestion"]);
    // ... and carries it over a comma
    assert_eq!(kinds("¿Qué quieres, Juan?"), ["Continuation", "WhQuestion"]);
    assert_eq!(kinds("¿Quieres algo, Juan?"), ["Continuation", "YesNoQuestion"]);
    assert_eq!(kinds("Si quieres, ¿cuándo vienes?"), ["Continuation", "WhQuestion"]);
    // ¿ in the middle of a clause: the question begins there
    assert_eq!(kinds("Juan ¿cuándo vienes?"), ["WhQuestion"]);
    assert_eq!(kinds("Juan cuándo vienes?"), ["YesNoQuestion"]);
}

#[test]
fn the_question_word_is_the_focus() {
    let process = |text: &str| {
        let chars: Vec<char> = text.chars().collect();
        super::frontend::process(&chars, Punctuation::Question, false, None)
    };
    assert_eq!(process("¿Cómo está Rafael").focus_word, 0);
    assert_eq!(process("¿De dónde eres").focus_word, 1);
    assert_eq!(process("¿Vienes").focus_word, -1);
}

#[test]
fn cardinals() {
    for (digits, expected) in [
        ("0", "cero"),
        ("16", "dieciséis"),
        ("21", "veintiuno"),
        ("22", "veintidós"),
        ("31", "treinta y uno"),
        ("100", "cien"),
        ("101", "ciento uno"),
        ("500", "quinientos"),
        ("700", "setecientos"),
        ("900", "novecientos"),
        ("1000", "mil"),
        ("1001", "mil uno"),
        ("2000", "dos mil"),
        ("21000", "veintiún mil"),
        ("100000", "cien mil"),
        ("1000000", "un millón"),
        ("2000000", "dos millones"),
        ("21000000", "veintiún millones"),
        ("1000000000", "mil millones"),
        ("1000000000000", "un billón"),
        ("1000000000000000000", "un trillón"),
        ("2000001", "dos millones uno"),
    ] {
        assert_eq!(numerals::cardinal(digits, Form::Name), expected, "{digits}");
    }
    assert_eq!(numerals::cardinal(&"9".repeat(80), Form::Name), ["nueve"; 80].join(" "));
    let reader = NumberReader::new(Language::Spanish);
    assert_eq!(reader.number_to_words("21"), "veintiuno");
    assert_eq!(reader.convert_digits("12 y 305"), "uno dos y tres cero cinco");
}

/// The code of an error is dictated (ISSUES.md I-179)
#[test]
fn a_hexadecimal_number_is_read_digit_by_digit() {
    let said = |text: &str, by_digit| {
        super::reading::read(text, by_digit)
            .replace(crate::text::marks::LETTER_CODE_MARK, "^")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    for by_digit in [false, true] {
        assert_eq!(said("Error 0x80070005.", by_digit), "Error cero X^ ocho cero cero siete cero cero cero cinco.");
        assert_eq!(said("(0xC0a5)", by_digit), "( cero X^ C^ cero A^ cinco)".replace("( ", "("));
    }
    // One digit may be a product, and a longer word is no number
    assert!(!said("0x5", false).contains('^') && !said("0x80zz", false).contains("X^"));
}

#[test]
fn numbers_agree_with_what_they_count() {
    check_numbers(&[
        ("21 personas", "veintiuna personas"),
        ("21 libros", "veintiún libros"),
        ("1 persona", "una persona"),
        ("1 libro", "un libro"),
        ("31 días", "treinta y un días"),
        ("200 personas", "doscientas personas"),
        ("200 000 personas", "doscientas mil personas"),
        ("21 000 toneladas", "veintiún mil toneladas"),
        ("21 águilas", "veintiún águilas"),
        ("221 armas", "doscientas veintiún armas"),
        ("1 noche", "una noche"),
        ("canal 1 transmite", "canal uno transmite"),
        ("21 de mayo", "veintiuno de mayo"),
        ("El 21.", "El veintiuno."),
        ("1 000 000 de personas", "un millón de personas"),
    ]);
}

#[test]
fn decimal_signs_and_thousands() {
    check_numbers(&[
        ("3,14", "tres coma catorce"),
        ("3.14", "tres punto catorce"),
        ("3.05", "tres punto cero cinco"),
        ("3.1416", "tres punto uno cuatro uno seis"),
        // The point is the decimal sign of es-419 and the comma groups
        ("1,234", "mil doscientos treinta y cuatro"),
        ("1.234", "uno punto doscientos treinta y cuatro"),
        // What only one convention can mean
        ("1,234.56", "mil doscientos treinta y cuatro punto cincuenta y seis"),
        ("1.234,56", "mil doscientos treinta y cuatro coma cincuenta y seis"),
        ("1.000.000", "un millón"),
        ("1,000,000", "un millón"),
        ("1 000 000", "un millón"),
        ("1 000 000 000 000", "un billón"),
        ("1\u{A0}000\u{202F}000", "un millón"),
        ("192.168.1.1", "ciento noventa y dos punto ciento sesenta y ocho punto uno punto uno"),
        // ISSUES.md I-150: with three digits in every group too
        ("192.168.100.200", "ciento noventa y dos punto ciento sesenta y ocho punto cien punto doscientos"),
        ("Es 192.16.100.200.", "Es ciento noventa y dos punto dieciséis punto cien punto doscientos."),
        ("1.200.100.300", "mil doscientos millones cien mil trescientos"),
        ("$1.200.100.200", "mil doscientos millones cien mil doscientos pesos"),
        ("1.200.100.200 pesos", "mil doscientos millones cien mil doscientos pesos"),
        ("007", "cero cero siete"),
        ("000", "cero cero cero"),
        ("-5 grados", "menos cinco grados"),
        ("10-15", "diez a quince"),
        ("3-1", "tres uno"),
    ]);
}

#[test]
fn times_dates_money_units_ordinals() {
    check_numbers(&[
        ("12:05", "doce y cinco"),
        ("a la 1:30", "a la una y treinta"),
        ("21:00", "veintiuna"),
        ("14:00 h", "catorce horas"),
        ("12:05:30", "doce horas cinco minutos y treinta segundos"),
        ("25:70", "veinticinco setenta"),
        ("12/05/2026", "doce de mayo de dos mil veintiséis"),
        ("2026-05-12", "doce de mayo de dos mil veintiséis"),
        ("05/23/2026", "veintitrés de mayo de dos mil veintiséis"),
        // As the NVDA add-on writes a date whose slashes NVDA would drop
        ("12. 5. 2026", "doce de mayo de dos mil veintiséis"),
        ("Hoy es 12. 5. 2026.", "Hoy es doce de mayo de dos mil veintiséis."),
        ("los puntos 1. 2. 3.", "los puntos uno. dos. tres."),
        ("el 1 de mayo de 2024", "el primero de mayo de dos mil veinticuatro"),
        ("$5", "cinco pesos"),
        ("$1", "un peso"),
        ("$1,234.50", "mil doscientos treinta y cuatro pesos con cincuenta centavos"),
        ("$1 000 000", "un millón de pesos"),
        // One point and three digits are thousands in an amount of money alone
        ("$1.500", "mil quinientos pesos"),
        ("$12.500", "doce mil quinientos pesos"),
        ("US$1.500", "mil quinientos dólares"),
        ("1.500 €", "mil quinientos euros"),
        ("1.500 pesos", "mil quinientos pesos"),
        ("1.201 libras", "mil doscientas una libras"),
        ("2.500 guaraníes", "dos mil quinientos guaraníes"),
        ("$1.500,50", "mil quinientos pesos con cincuenta centavos"),
        ("$3.50", "tres pesos con cincuenta centavos"),
        ("$0.50", "cincuenta centavos"),
        ("-$0.01", "menos un centavo"),
        ("0,50 €", "cincuenta céntimos"),
        ("$0.00", "cero pesos"),
        ("$0.985", "cero punto novecientos ochenta y cinco pesos"),
        ("1.500 kg", "uno punto quinientos kilogramos"),
        ("1.500 personas", "uno punto quinientos personas"),
        ("1.325 millones de pesos", "uno punto trescientos veinticinco millones de pesos"),
        // The minus of an amount, before the currency or after it
        ("-$1,500", "menos mil quinientos pesos"),
        ("Saldo −US$ 3.50", "Saldo menos tres dólares con cincuenta centavos"),
        ("$-1,500", "menos mil quinientos pesos"),
        ("$5-$10", "cinco pesos-diez pesos"),
        ("$5 millones", "cinco millones de pesos"),
        ("US$ 1,5 millones", "uno coma cinco millones de dólares"),
        ("$1.325 millones", "uno punto trescientos veinticinco millones de pesos"),
        ("$1 millón", "un millón de pesos"),
        ("$21 mil", "veintiún mil pesos"),
        ("$5 mil millones", "cinco mil millones de pesos"),
        ("$5 millones de dólares", "cinco millones de dólares"),
        ("$5 millones de deuda", "cinco millones de pesos de deuda"),
        ("$5, mil gracias", "cinco pesos, mil gracias"),
        ("200 balboas", "doscientos balboas"),
        ("21 lempiras", "veintiún lempiras"),
        ("200 córdobas", "doscientos córdobas"),
        ("US$ 21", "veintiún dólares"),
        ("B/. 2.01", "dos balboas con un centésimo"),
        ("5 €", "cinco euros"),
        ("£21", "veintiuna libras"),
        ("1 km", "un kilómetro"),
        ("25 km/h", "veinticinco kilómetros por hora"),
        ("20 °C", "veinte grados Celsius"),
        ("1 h", "una hora"),
        ("5kg", "cinco kilogramos"),
        ("el 1.er piso", "el primer piso"),
        ("3.º libro", "tercer libro"),
        ("2.ª parte", "segunda parte"),
        ("7.º", "séptimo"),
        ("18.º piso", "decimoctavo piso"),
        ("21.ª edición", "vigesimoprimera edición"),
        ("2do año", "segundo año"),
        ("3ra vez", "tercera vez"),
        ("siglo V", "siglo quinto"),
        ("siglo XXI", "siglo veintiuno"),
        ("Felipe IV", "Felipe cuarto"),
        ("Luis XVI", "Luis dieciséis"),
        ("el II Congreso", "el segundo Congreso"),
        ("Vitamina C y Plan V", "Vitamina C y Plan V"),
        ("1/2 taza", "media taza"),
        ("1/2 litro", "medio litro"),
        ("1/2", "un medio"),
        ("2 1/2 tazas", "dos y media tazas"),
        ("½ taza", "media taza"),
        ("24/7", "veinticuatro siete"),
        ("+507 6123-4567", "más cinco cero siete, seis uno dos tres, cuatro cinco seis siete"),
        ("6123-4567", "seis uno dos tres, cuatro cinco seis siete"),
        ("1991-2000", "mil novecientos noventa y uno a dos mil"),
    ]);
}

#[test]
fn letters_and_signs_are_spelled_by_their_names() {
    for (character, name) in [
        ("ñ", "eñe"),
        ("Ñ", "eñe"),
        ("h", "hache"),
        ("v", "uve"),
        ("w", "doble u"),
        ("y", "ye"),
        ("á", "a con acento"),
        ("ü", "u con diéresis"),
        ("¿", "abre interrogación"),
        ("?", "cierra interrogación"),
        ("¡", "abre exclamación"),
        ("!", "cierra exclamación"),
        ("7", "siete"),
        (" ", "espacio"),
    ] {
        assert_eq!(words::spelled_name(character), Some(name), "{character}");
    }
    for letter in ('a'..='z').chain("áéíóúüñ".chars()) {
        assert!(words::spelled_name(&letter.to_string()).is_some(), "{letter}");
    }
    assert_eq!(words::spelled_name("ab"), None);
    assert_eq!(words::spelled_name("ж"), None);
}

#[test]
fn the_users_accent_entries() {
    let mut user = lexicon::Lexicon::default();
    assert_eq!(user.add("W'agner"), Ok(()));
    assert_eq!(user.add("vídeo"), Ok(()));
    assert!(user.add("video").is_err() && user.add("v'id'eo").is_err() && user.add("vi'deo").is_err());
    assert!(user.add("dos p'alabras").is_err() && user.add("").is_err());
    let process = |text: &str, user: Option<&lexicon::Lexicon>| {
        super::frontend::transcribe(&text.chars().collect::<Vec<_>>(), Punctuation::Period, user).0
    };
    assert_eq!(process("Wagner", None), "baɣ̞.ˈneɾ");
    assert_eq!(process("Wagner", Some(&user)), "ˈbaɣ̞.neɾ");
}

#[test]
fn an_accent_entry_is_spanish_only_when_it_says_so() {
    use crate::text::frontend::UserLexicon;
    let json = r#"{"entries":[{"word":"v'ideo","language":"es"},{"word":"kontr'o:l*"},{"verb":"x","language":"es"}]}"#;
    let (lexicon, report) = UserLexicon::parse(json);
    assert_eq!((report.words, report.rejected), (2, 1));
    assert_eq!(report.first_error, "x: Spanish has word entries only");
    assert_eq!(lexicon.spanish.len(), 1);
    let (lexicon, _) =
        UserLexicon::parse_files(&[("accents_es.json", r#"{"entries":[{"word":"v'ideo"}]}"#, Some(Language::Spanish))]);
    assert_eq!(lexicon.spanish.len(), 1);
    assert!(lexicon.words.is_empty() && lexicon.slovenian.is_empty());
}

/// Every phone of any text is Spanish, and nothing the front end meets makes
/// it fail.
#[test]
fn any_text_gives_spanish_phones() {
    const PIECES: &[&str] = &[
        "a",
        "y",
        "Y",
        "h",
        "qu",
        "gü",
        "güe",
        "x",
        "cc",
        "ll",
        "rr",
        "ñ",
        "á",
        "ü",
        "ÿ",
        "w",
        "¿",
        "?",
        "¡",
        "!",
        ",",
        ".",
        ":",
        " ",
        "'",
        "’",
        "-",
        "/",
        "%",
        "$",
        "€",
        "1",
        "21",
        "000",
        ".5",
        ",7",
        "º",
        "ª",
        "°",
        "km",
        "B/.",
        "Sr.",
        "II",
        "IV",
        "ж",
        "字",
        "\u{301}",
        "\u{FDD0}",
        "\u{FDD1}",
        "\u{FDD2}",
        "\u{FDE0}",
        "\u{2024}",
        "+",
        "(",
        ")",
        "½",
        "mente",
        "hui",
        "iu",
        "uu",
        "ii",
        "sh",
        "zz",
        "@",
        "\n",
        "mil",
        "de",
        "12:05",
        "12/05/2026",
    ];
    let mut seed = 20_261_203_u64;
    let mut next = |n: usize| {
        seed ^= seed << 13;
        seed ^= seed >> 7;
        seed ^= seed << 17;
        usize::try_from(seed % n as u64).unwrap()
    };
    let rules = crate::languages::rules(Language::Spanish);
    let frontend = rules.frontend();
    let reader = NumberReader::new(Language::Spanish);
    for _ in 0..20_000 {
        let text: String = (0..1 + next(12)).map(|_| PIECES[next(PIECES.len())]).collect();
        let words = reader.convert_numbers(&text::rewrite(&text::normalize(&text)));
        let _ = reader.convert_digits(&text);
        let chars: Vec<char> = words.chars().collect();
        let utterance = frontend.process(&chars, Punctuation::Period, false);
        for phone in &utterance.phones {
            assert!(super::phones::ALL.contains(&phone.ph), "{text:?}: {:?}", phone.ph);
        }
        let _ = inspect(&text);
    }
}
