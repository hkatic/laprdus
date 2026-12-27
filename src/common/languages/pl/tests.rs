//! Direct front-end tests for Polish.

use crate::formant::phones::{Accent, Ph};
use crate::language::Language;
use crate::languages::Frontend;
use crate::prosody::{ClauseKind, Melody, Utterance};
use crate::text::numbers::NumberReader;
use crate::text::{Frontend as _, Punctuation};

fn chars(text: &str) -> Vec<char> {
    text.chars().collect()
}

fn polish() -> Frontend {
    Frontend::new(Language::Polish)
}

/// A clause read with letter names.
fn read(frontend: &Frontend, text: &str, punct: Punctuation) -> Utterance {
    frontend.process(&chars(text), punct, false)
}

/// The index of the stressed syllable of each word of a statement that has
/// one, counted from the word's end (1 = the last syllable).
fn stresses(frontend: &Frontend, text: &str) -> Vec<usize> {
    let utterance = read(frontend, text, Punctuation::Period);
    let mut out = Vec::new();
    let words = utterance.phones.last().map_or(0, |phone| phone.word + 1);
    for word in 0..words {
        let nuclei: Vec<_> = utterance.phones.iter().filter(|phone| phone.word == word && phone.nucleus).collect();
        if let Some(at) = nuclei.iter().position(|phone| phone.stressed) {
            out.push(nuclei.len() - at);
        }
    }
    out
}

/// The language is one of the engine's, with its own rules
#[test]
fn polish_is_a_language_of_the_engine() {
    assert_eq!(Language::parse("pl"), Some(Language::Polish));
    let frontend = polish();
    let utterance = read(&frontend, "Dobry wieczor", Punctuation::Period);
    assert!(!utterance.phones.is_empty());
    assert_eq!(utterance.kind, ClauseKind::Statement);
    // Every Polish word has the plain accent, never a tone, and no long vowel
    for phone in &utterance.phones {
        assert!(matches!(phone.accent, Accent::None | Accent::Neutral));
        assert!(!phone.is_long);
    }
}

/// The stress is on the second syllable from the end (the ZPE lesson "Zasady
/// akcentowania wyrazów w języku polskim"; Wielki słownik poprawnej
/// polszczyzny PWN)
#[test]
fn the_stress_is_on_the_second_syllable_from_the_end() {
    let frontend = polish();
    assert_eq!(stresses(&frontend, "recepta"), [2]);
    assert_eq!(stresses(&frontend, "warszawianka"), [2]);
    assert_eq!(stresses(&frontend, "dom"), [1]);
    assert_eq!(stresses(&frontend, "dobry wieczor"), [2, 2]);
}

/// Digraphs are one sound each
#[test]
fn digraphs_are_one_sound() {
    let frontend = polish();
    let sounds = |text: &str| -> Vec<Ph> {
        read(&frontend, text, Punctuation::Period).phones.iter().map(|phone| phone.ph).collect()
    };
    assert_eq!(sounds("szal"), [Ph::Sh, Ph::A, Ph::LPl]);
    assert_eq!(sounds("czas"), [Ph::Ch, Ph::A, Ph::S]);
    assert_eq!(sounds("chata"), [Ph::H, Ph::A, Ph::T, Ph::A]);
    assert_eq!(sounds("rzeka"), [Ph::Zh, Ph::Eh, Ph::K, Ph::A]);
    assert_eq!(sounds("dzwon"), [Ph::DzPl, Ph::V, Ph::Oh, Ph::N]);
}

/// y, ś, ź and dz are phones of their own; y is a vowel between i and e
/// (Jassem 1992; Nowak 2006), the nasal glides are glides, and ś, ź, dz start
/// as the ś, ź and dz of the other languages
#[test]
fn the_polish_phones() {
    use crate::formant::phones::PhClass;
    let frontend = polish();
    let sounds = |text: &str| -> Vec<Ph> {
        read(&frontend, text, Punctuation::Period).phones.iter().map(|phone| phone.ph).collect()
    };
    assert_eq!(sounds("być"), [Ph::B, Ph::Y, Ph::Tj]);
    assert_eq!(sounds("oś"), [Ph::Oh, Ph::SoftS]);
    assert_eq!(sounds("źle"), [Ph::SoftZ, Ph::LPl, Ph::Eh]);
    let (y, i, e) = (Ph::Y.def(), Ph::IPl.def(), Ph::E.def());
    assert!(Ph::Y.is_vowel());
    assert!(y.f[0] > i.f[0] && y.f[0] < e.f[0], "F1 of y");
    assert!(y.f[1] < i.f[1] && y.f[1] < e.f[1], "F2 of y");
    assert_eq!(Ph::Wn.class(), PhClass::Glide);
    assert_eq!(Ph::Jn.class(), PhClass::Glide);
    assert_eq!(Ph::SoftS.def(), Ph::Sj.def());
    assert_eq!(Ph::SoftZ.def(), Ph::Zj.def());
    assert_eq!(Ph::DzPl.def(), Ph::Dz.def());
}

/// The careful standard pronunciation of B. Dunaj, "Zasady poprawnej
/// wymowy polskiej", Język Polski 86/3 (2006): each row a word or phrase of
/// that paper (or one of its kind) with the section it comes from, the
/// stress on the second syllable from the end
#[test]
fn the_pronunciation_of_dunaj_2006() {
    let frontend = polish();
    for (text, expected, section) in [
        // ą and ę: at the end ą nasal, ę oral (1.1)
        ("idą", "'idOw̃", "1.1"),
        ("idę", "'idE", "1.1"),
        // before a fricative the nasal glide, before ś and ź the palatal one
        // (1.2)
        ("kęs", "k'Ew̃s", "1.2"),
        ("wąchać", "v'Ow̃hać", "1.2"),
        ("gęś", "g'Ej̃ś", "1.2"),
        // before a stop or an affricate the nasal consonant of its place
        // (1.2 a-d)
        ("zęby", "z'Emby", "1.2 a"),
        ("kąpać", "k'Ompać", "1.2 a"),
        ("mądry", "m'Ondry", "1.2 b"),
        ("ręczny", "r'Enčny", "1.2 b"),
        ("chęć", "h'Enjć", "1.2 c"),
        ("sędzia", "s'Enjđa", "1.2 c"),
        ("ręka", "r'Eŋka", "1.2 d"),
        // piętnaście, dziewiętnaście: a plain e (1.2)
        ("piętnaście", "pjEtn'aśćE", "1.2"),
        ("dziewiętnasty", "đEvjEtn'asty", "1.2"),
        // before l and ł the oral vowel (1.2)
        ("wzięli", "vź'Eli", "1.2"),
        ("wziął", "vź'Ow", "1.2"),
        // i at the head of a word without j (3)
        ("igła", "'igwa", "3"),
        // i after a vowel with j (4.1, 4.2), not after a prefix (4.4)
        ("moi", "m'Oji", "4.1"),
        ("kraina", "kraj'ina", "4.2"),
        ("zainteresować", "zaintErEs'Ovać", "4.4"),
        // loans in -izm, -ista, -oid as written first (4.3; WSJP ateista,
        // egoizm [egoism], android [andro-id])
        ("ateista", "atE'ista", "4.3"),
        ("egoizm", "Eg'Oism", "4.3"),
        ("android", "andr'Oit", "4.3"),
        // au, eu: two vowels after a prefix and in laurka, -eusz, -eum,
        // neutr-; a diphthong in loans (5.1, 5.2)
        ("nauka", "na'uka", "5.1"),
        ("zaufanie", "zauf'anjE", "5.1"),
        ("auto", "'awtO", "5.1"),
        ("laurka", "la'urka", "5.1"),
        ("euro", "'EwrO", "5.2"),
        ("jubileusz", "jubil'Euš", "5.2"),
        ("liceum", "lic'Eum", "5.2"),
        // -ii, -ji with a j (6), ńj in mania (18.6)
        ("arii", "'arji", "6"),
        ("Azji", "'azji", "6"),
        // pi, bi, mi, wi before a vowel: the consonant and a j (8, 9)
        ("piasek", "pj'asEk", "8"),
        ("miasto", "mj'astO", "8"),
        ("biologia", "bjOl'Ogja", "9"),
        ("dieta", "dj'Eta", "9"),
        // kie, gie: k and g with a j (10 b)
        ("kiedy", "kj'Edy", "10"),
        // nk, ng: the velar n (13)
        ("bank", "b'aŋk", "13.2"),
        ("panienka", "panj'Eŋka", "13.1"),
        // ł is [u̯] (14), h is ch (15)
        ("hałas", "h'awas", "15"),
        // ń: at the end ń, before a fricative [j̃], before a stop j and the
        // nasal of its place (16)
        ("koń", "k'Onj", "16.1"),
        ("koński", "k'Oj̃ski", "16.2"),
        ("końcowy", "kOjnc'Ovy", "16.3"),
        ("hańba", "h'ajmba", "16.3"),
        // the end of a word before a pause is voiceless (17)
        ("bób", "b'up", "17"),
        ("napad", "n'apat", "17"),
        ("staw", "st'af", "17"),
        ("nóż", "n'uš", "17"),
        ("paź", "p'aś", "17"),
        ("gwiazd", "gvj'ast", "17"),
        ("miedź", "mj'Eć", "17"),
        // a cluster takes the voicing of its last obstruent (18.1)
        ("kredka", "kr'Etka", "18.1"),
        ("grubszy", "gr'upšy", "18.1"),
        ("liczba", "l'idžba", "18.1"),
        ("prośba", "pr'Oźba", "18.1"),
        ("Afganistan", "avganj'istan", "18.1"),
        // rz and w after a voiceless consonant (18.1)
        ("przykro", "pš'ykrO", "18.1"),
        ("trzeba", "tš'Eba", "18.1"),
        ("kwas", "kf'as", "18.1"),
        ("świat", "śfj'at", "18.1"),
        ("twardy", "tf'ardy", "18.1"),
        // the final -zm and -źń, the final -dł (18.3)
        ("romantyzm", "rOm'antysm", "18.3.1"),
        ("bojaźń", "b'Ojaśnj", "18.3.1"),
        ("jadł", "j'atw", "18.3.2"),
        ("mógł", "m'ukw", "18.3.2"),
        // a final double consonant of a loan is one (18.2; WSJP boss [bos],
        // grill [gril])
        ("boss", "b'Os", "18.2"),
        ("grill", "gr'il", "18.2"),
        // warszawski with fsk (18.5)
        ("warszawski", "varš'afski", "18.5"),
        // matce, radca with tc (18.9)
        ("radca", "r'atca", "18.9"),
        // rozcinać with sć (18.10)
        ("rozcinać", "rOsć'inać", "18.10"),
        // across words: a preposition keeps its voicing before a vowel and
        // takes that of an obstruent
        ("w oknie", "v 'OknjE", "17"),
        ("z ojcem", "z 'OjcEm", "17"),
        ("w szkole", "f šk'OlE", "18.1"),
        ("jak dobrze", "j'ag d'ObžE", "18.1"),
    ] {
        assert_eq!(phones(&frontend, text), expected, "{text} (Dunaj 2006, {section})");
    }
}

/// The notation of the Polish lexicon: ' before the stressed vowel, - between
/// two letters that are two sounds, spelling=reading, * for a stem
#[test]
fn the_notation_of_the_polish_lexicon() {
    use super::lexicon::Lexicon;
    let entry = Lexicon::parse(&chars("Mar-zn*")).expect("a stem");
    assert!(entry.stem);
    assert_eq!(entry.spelling, chars("marzn"));
    assert_eq!(entry.reading.letters, chars("mar-zn"));
    let entry = Lexicon::parse(&chars("jury=ż'iri")).expect("a reading");
    assert_eq!(entry.spelling, chars("jury"));
    assert_eq!(entry.reading.letters, chars("żiri"));
    assert_ne!(entry.reading.marks[1], 0, "the stress on the i");
    for (bad, why) in [
        ("m'at'em", "two stresses"),
        ("ab'", "' before nothing"),
        ("-ab", "- at the head"),
        ("tr'", "no vowel after '"),
        ("brr", "no vowel"),
        ("ab=c", "a reading without a vowel"),
        ("sin'us=s-inus", "marks on both sides"),
        ("sinus=s-inus*", "a stem's reading for a word"),
        ("kontr'o:l*", "the length mark of Croatian"),
        ("", "nothing"),
    ] {
        assert!(Lexicon::parse(&chars(bad)).is_err(), "{bad}: {why}");
    }
}

/// The readings WSJP gives where the rules read otherwise (the tables
/// `ika_stems.txt` and `wsjp.txt` of `polish_words.py wsjp`): every entry
/// well formed, a stem in -ika/-yka in every form as long as the nominative,
/// a loan's respelling, a hyphen and a stress in the forms of the word; the
/// hand entries of -dziesiąt without the ć
#[test]
fn the_readings_of_wsjp() {
    let frontend = polish();
    let mut count = 0;
    for entry in super::lexicon::wsjp_entries() {
        assert!(super::lexicon::Lexicon::parse(&chars(entry)).is_ok(), "{entry}");
        count += 1;
    }
    assert!(count > 500, "the WSJP table has {count} entries");
    for (text, expected, source) in [
        ("krytyka krytyki krytyką krytykami", &[3, 3, 3, 2][..], "WSJP 36679 [krYtyka]"),
        ("technika technice", &[3, 3], "WSJP 20196"),
        ("eugenika", &[3], "WSJP 57288 [eu̯-gEnika]"),
        ("autorytet", &[3], "WSJP 5808 [au-tOrytet]"),
        ("technikum", &[3], "WSJP 44485 [tEchnikum]"),
        // A form the table reads without a stress mark keeps the rules'
        // stress: the host of a mobile ending (WSJP 18670 [mar-znąć])
        ("marznęliśmy marznąłbym", &[3, 3], "Dunaj § 19.3, 19.4"),
    ] {
        assert_eq!(stresses(&frontend, text), expected, "{text} ({source})");
    }
    for (text, expected, source) in [
        ("weekend weekendu", "w'ikEnt wik'Endu", "WSJP 31377 łIkend"),
        ("keyboard keyboardu", "k'ibOrt kib'Ordu", "WSJP 59619 [kibort]"),
        ("city", "s'ity", "WSJP 32327 [s-ity]"),
        ("zignoruję zignorować", "zignOr'ujE zignOr'Ovać", "WSJP 32196 [z-ignorować]"),
        ("podziemie podziemia", "pOdź'EmjE pOdź'Emja", "WSJP 17879 [pod-ziemie]"),
        ("pięćdziesiąt", "pjEnjđ'EśOnt", "WSJP 37542 [pieńdziesiont]"),
        ("sześćdziesiąt", "šEźđ'EśOnt", "WSJP 37649 [szeździesiont]"),
        ("dziewięćdziesiąt", "đEvjEnjđ'EśOnt", "WSJP 37564 [dziewieńdziesiont]"),
    ] {
        assert_eq!(phones(&frontend, text), expected, "{text} ({source})");
    }
}

/// The user's accent entries for Polish: in the notation of the Polish
/// lexicon, with "language": "pl" or without a language; the text's own
/// accent marks win, and the other languages do not read them
#[test]
fn the_users_polish_entries() {
    use crate::text::frontend::UserLexicon;
    let (user, report) = UserLexicon::parse(
        r#"{"entries": [
            {"word": "rep'ertuar", "language": "pl"},
            {"word": "mar-zic*", "language": "pl"},
            {"word": "sinatra=s-inatra", "language": "pl"},
            {"word": "men'u"},
            {"word": "m'at'em", "language": "pl"},
            {"verb": "ur'e:d=i", "language": "pl"}
        ]}"#,
    );
    assert_eq!(report.rejected, 2, "{report:?}");
    let mut frontend = polish();
    assert_eq!(phones(&frontend, "repertuar"), "rEpErt'uar");
    // The rules read the name Marzicki with rz and Sinatra with a soft s;
    // the user's stem and word read them otherwise
    assert_eq!(phones(&frontend, "Marzicki"), "maž'icki");
    assert_eq!(phones(&frontend, "Sinatra"), "śin'atra");
    frontend.set_user_lexicon(Some(user.clone()));
    assert_eq!(phones(&frontend, "repertuar"), "rEp'Ertuar");
    assert_eq!(phones(&frontend, "Repertuar"), "rEp'Ertuar");
    assert_eq!(phones(&frontend, "Marzicki"), "marź'icki");
    assert_eq!(phones(&frontend, "Marzicka"), "marź'icka");
    assert_eq!(phones(&frontend, "Sinatra"), "sin'atra");
    assert_eq!(phones(&frontend, "menu"), "mEn'u");
    // An accent mark in the text wins
    assert_eq!(phones(&frontend, "repertua\u{301}r"), "rEpErtu'ar");
    // Croatian reads none of the Polish entries
    let mut croatian = Frontend::new(Language::Croatian);
    let before = phones_of(&read(&croatian, "repertuar sinatra", Punctuation::Period));
    croatian.set_user_lexicon(Some(user));
    assert_eq!(phones_of(&read(&croatian, "repertuar sinatra", Punctuation::Period)), before);
}

/// The stress: the second syllable from the end, and the classes and words
/// of the sources that depart from it. Each row the phrase, its stresses
/// counted from the end of each word or group (1 the last syllable), and
/// the source
#[test]
fn the_stress_of_the_sources() {
    let frontend = polish();
    for (text, expected, source) in [
        ("droga wyprawa pogodny napisali", &[2, 2, 2, 2][..], "Dunaj § 19"),
        // -ika/-yka and the persons in -ik/-yk, in the forms as long as the
        // nominative or the genitive
        ("matematyka matematyki matematyką", &[3, 3, 3], "Dunaj § 19.1; ZPE"),
        ("muzyka logika gramatyka", &[3, 3, 3], "Dunaj § 19.1"),
        ("matematyk matematyka matematykiem matematycy", &[2, 3, 3, 3], "Dunaj § 19.2"),
        ("matematykami matematykowi politykami fizykowi", &[2, 2, 2, 2], "ZPE"),
        ("pirotechnika katolików katolikami", &[3, 3, 2], "University of Gdańsk"),
        ("narkotyki kanonika Fryderyka", &[2, 2, 2], "University of Gdańsk"),
        // The mobile endings: the host stressed as a word of its own
        ("pisaliśmy rozmawiałyśmy skoczyliście czytałyście", &[3, 3, 3, 3], "Dunaj § 19.3"),
        ("pisałbym czytałbyś robiłaby skoczyłyby wygraliby", &[3, 3, 3, 3, 3], "Dunaj § 19.4"),
        ("napisalibyśmy przeczytałybyście odpowiedzielibyście", &[4, 4, 4], "Dunaj § 19"),
        ("abyście żebyśmy jeśliby ponieważby", &[3, 3, 3, 3], "ZPE"),
        ("żałoby specjaliście soliście", &[2, 2, 2], "SGJP: a noun, not a verb form"),
        // The numerals of 400 to 900 and -kroć
        ("czterysta czterystoma pięciuset siedemset dziewięćset", &[3, 2, 3, 3, 3], "Dunaj § 19.5"),
        ("częstokroć kilkakroć tysiąckroć", &[3, 3, 3], "Dunaj § 19.5; ZPE"),
        // Words of their own, as WSJP gives them first
        ("prezydent prezydenta uniwersytet rzeczpospolita", &[3, 2, 3, 3], "WSJP"),
        ("ryzyko kinderbal minimum", &[3, 3, 3], "WSJP; Dunaj § 19.6"),
        ("komitet nauka", &[2, 2], "WSJP: the second from the end first; nauka on the third colloquial"),
        // The last syllable
        ("menu jury foyer atelier aperitif", &[1, 1, 1, 1, 1], "WSJP; Dunaj § 19"),
        ("ahoj ojej eksmąż wicekról", &[1, 1, 1, 1], "Dunaj § 19"),
        ("wicemistrz arcymistrz", &[2, 2], "WSJP"),
        // Groups: a one-syllable verb after nie, a pronoun after a
        // preposition, the set phrases; the noun after a preposition
        ("nie wiem", &[2], "Czesak 2004"),
        ("nie żałuję", &[2], "Czesak 2004"),
        ("do nas", &[2], "Czesak 2004"),
        ("koło nas", &[2], "Czesak 2004"),
        ("na wieś", &[2], "Czesak 2004"),
        ("za mąż", &[2], "Czesak 2004; Kłosińska 2018"),
        ("bez burz", &[1], "Kłosińska 2018"),
        ("za wsią", &[1], "Kłosińska 2018"),
        ("w ogóle", &[3], "Dunaj § 19.6"),
    ] {
        assert_eq!(stresses(&frontend, text), expected, "{text} ({source})");
    }
    // Every hand entry of the lexicon is well formed
    for entry in super::lexicon::hand_entries() {
        assert!(super::lexicon::Lexicon::parse(&chars(entry)).is_ok(), "{entry}");
    }
}

/// Questions: a question word makes a wh-question
#[test]
fn question_words_open_a_wh_question() {
    let frontend = polish();
    assert_eq!(read(&frontend, "Gdzie mieszkasz", Punctuation::Question).kind, ClauseKind::WhQuestion);
    assert_eq!(read(&frontend, "Czy to prawda", Punctuation::Question).kind, ClauseKind::YesNoQuestion);
    assert_eq!(read(&frontend, "To prawda", Punctuation::Question).kind, ClauseKind::YesNoQuestion);
}

/// Every Polish clause carries the Polish melody (`melody.rs`): the shallow
/// fall that ends a statement and the falling wh-question; the other
/// languages keep the model's own values (2026-12-07)
#[test]
fn polish_clauses_carry_the_polish_melody_2026_12_07() {
    let frontend = polish();
    for (text, punct, kind) in [
        ("To jest twój klient", Punctuation::Period, ClauseKind::Statement),
        ("To jest twój klient", Punctuation::Exclamation, ClauseKind::Exclamation),
        ("To jest twój klient", Punctuation::Question, ClauseKind::YesNoQuestion),
        ("Czy to jest twój klient", Punctuation::Question, ClauseKind::YesNoQuestion),
        ("Kiedy wracasz", Punctuation::Question, ClauseKind::WhQuestion),
        ("Kupiłem chleb", Punctuation::Comma, ClauseKind::Continuation),
        ("klient", Punctuation::Period, ClauseKind::Statement),
    ] {
        let utterance = read(&frontend, text, punct);
        assert_eq!(utterance.kind, kind, "{text}");
        assert_eq!(utterance.melody, super::melody::MELODY, "{text}");
    }
    const {
        assert!(!super::melody::MELODY.wh_question_rises);
        assert!(super::melody::MELODY.statement_fall < Melody::SHARED.statement_fall);
    }
    for language in [Language::Croatian, Language::Serbian, Language::Bosnian, Language::Slovenian] {
        let other = Frontend::new(language);
        assert_eq!(read(&other, "To je to", Punctuation::Period).melody, Melody::SHARED, "{language:?}");
    }
}

/// Text of any kind is read without a panic
#[test]
fn any_text_is_read() {
    let frontend = polish();
    for text in
        ["", " ", "w", "z", "W", "123", "!?", "ąęółńśźż", "ĄĘÓŁŃŚŹŻ", "Привет", "a\u{301}\u{301}", "😀", "x q v"]
    {
        for letter_sounds in [false, true] {
            let _ = frontend.process(&chars(text), Punctuation::Period, letter_sounds);
        }
    }
    for letter in ["a", "b", "w", "y", "q", "ż", ""] {
        let _ = frontend.letter_sound(&chars(letter));
    }
}

/// The cardinal number words (SGJP; WSJP PAN)
#[test]
fn cardinal_number_words() {
    let reader = NumberReader::new(Language::Polish);
    for (number, words) in [
        ("0", "zero"),
        ("7", "siedem"),
        ("15", "piętnaście"),
        ("19", "dziewiętnaście"),
        ("21", "dwadzieścia jeden"),
        ("40", "czterdzieści"),
        ("99", "dziewięćdziesiąt dziewięć"),
        ("100", "sto"),
        ("200", "dwieście"),
        ("400", "czterysta"),
        ("900", "dziewięćset"),
        ("999", "dziewięćset dziewięćdziesiąt dziewięć"),
        ("1000", "tysiąc"),
        ("1918", "tysiąc dziewięćset osiemnaście"),
        ("2000", "dwa tysiące"),
        ("2026", "dwa tysiące dwadzieścia sześć"),
        ("5000", "pięć tysięcy"),
        ("12000", "dwanaście tysięcy"),
        ("21000", "dwadzieścia jeden tysięcy"),
        ("22000", "dwadzieścia dwa tysiące"),
        ("100000", "sto tysięcy"),
        ("1000000", "milion"),
        ("2000000", "dwa miliony"),
        ("5000000", "pięć milionów"),
        ("1000000000", "miliard"),
        ("2000000000", "dwa miliardy"),
        // A number that ends in jeden takes the genitive plural of every
        // scale word
        ("21000000", "dwadzieścia jeden milionów"),
        ("101000000", "sto jeden milionów"),
        ("31000000000", "trzydzieści jeden miliardów"),
        ("22000000", "dwadzieścia dwa miliony"),
        ("12000000", "dwanaście milionów"),
        // The long scale (WSJP bilion, biliard; SGJP trylion, tryliard,
        // kwadrylion)
        ("1000000000000", "bilion"),
        ("3000000000000", "trzy biliony"),
        ("1000000000000000", "biliard"),
        ("1000000000000000000", "trylion"),
        ("5000000000000000000000", "pięć tryliardów"),
        ("1000000000000000000000000", "kwadrylion"),
    ] {
        assert_eq!(reader.number_to_words(number), words, "{number}");
    }
    assert_eq!(reader.convert_numbers("3,14"), "trzy przecinek czternaście");
}

/// A number agrees with the noun it counts and takes the case of the
/// preposition before it, as SGJP declines the numerals (dwie, dwiema, dwóm,
/// dwaj, dwóch, dwoje, pięciu, pięcioma, jedną, jednego); the units and
/// currencies as the Rada Języka Polskiego writes them (6.1: zł, gr, kg, km,
/// €, $), procent unchanged after a number (Wielki słownik poprawnej
/// polszczyzny PWN)
#[test]
fn the_numerals_agree_with_their_nouns() {
    let reader = NumberReader::new(Language::Polish);
    for (text, expected) in [
        // 1: the adjective jeden in the noun's gender and case
        ("1 dom", "jeden dom"),
        ("1 osoba", "jedna osoba"),
        ("1 dziecko", "jedno dziecko"),
        ("widzę 1 osobę", "widzę jedną osobę"),
        ("z 1 osobą", "z jedną osobą"),
        // 2 to 4 with the nominative plural; the masculine personal dwaj with
        // the nominative, dwóch with the genitive; the collectives
        ("2 domy", "dwa domy"),
        ("2 osoby", "dwie osoby"),
        ("2 studenci", "dwaj studenci"),
        ("2 studentów", "dwóch studentów"),
        ("4 studenci", "czterej studenci"),
        ("2 dzieci", "dwoje dzieci"),
        ("2 drzwi", "dwoje drzwi"),
        ("22 osoby", "dwadzieścia dwie osoby"),
        // 5 and up, 12 to 14 and the compounds ending in jeden with the
        // genitive plural
        ("5 domów", "pięć domów"),
        ("5 studentów", "pięciu studentów"),
        ("5 dzieci", "pięcioro dzieci"),
        ("21 lat", "dwadzieścia jeden lat"),
        ("22 studentów", "dwudziestu dwóch studentów"),
        ("101 osób", "sto jeden osób"),
        // The case of the preposition
        ("do 5 lat", "do pięciu lat"),
        ("do 2 dzieci", "do dwojga dzieci"),
        ("z 5 osobami", "z pięcioma osobami"),
        ("z 2 osobami", "z dwiema osobami"),
        ("z 2 kotami", "z dwoma kotami"),
        ("z 2 dziećmi", "z dwoma dziećmi"),
        ("w 3 domach", "w trzech domach"),
        ("dzięki 2 osobom", "dzięki dwóm osobom"),
        // Groups of three digits with spaces
        ("10 000 osób", "dziesięć tysięcy osób"),
        ("1 500 000", "milion pięćset tysięcy"),
        // Units and currencies
        ("1 zł", "jeden złoty"),
        ("2 zł", "dwa złote"),
        ("5 zł", "pięć złotych"),
        ("12,50 zł", "dwanaście złotych pięćdziesiąt groszy"),
        ("0,50 zł", "pięćdziesiąt groszy"),
        ("1 299 zł", "tysiąc dwieście dziewięćdziesiąt dziewięć złotych"),
        ("100 PLN", "sto złotych"),
        ("1 €", "jedno euro"),
        ("2 $", "dwa dolary"),
        ("do 5 €", "do pięciu euro"),
        ("5 %", "pięć procent"),
        ("2 %", "dwa procent"),
        ("do 5 %", "do pięciu procent"),
        ("25 °C", "dwadzieścia pięć stopni Celsjusza"),
        ("2 h", "dwie godziny"),
        ("do 10 kg", "do dziesięciu kilogramów"),
        ("5 tys.", "pięć tysięcy"),
        ("3 mln zł", "trzy miliony złotych"),
    ] {
        assert_eq!(reader.convert_numbers(text), expected, "{text}");
    }
    // A telephone number's groups are not one number
    assert!(!reader.convert_numbers("123 456 789").contains("milion"));
}

/// Ordinals, dates, years, hours and telephone numbers (the ordinals as SGJP
/// declines them; the tens and ones declining, the hundreds and thousands
/// before them cardinals, as Wielki słownik poprawnej polszczyzny PWN has it;
/// the hour as the feminine ordinal of godzina; the national numbers of nine
/// digits)
#[test]
fn ordinals_dates_hours_and_telephone_numbers() {
    let reader = NumberReader::new(Language::Polish);
    let plain = |text: &str| {
        reader
            .convert_numbers(text)
            .replace(crate::text::marks::MINOR_BREAK_MARK, "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    for (text, expected) in [
        // An ordinal with a period before a noun, in its gender and case
        ("3. miejsce", "trzecie miejsce"),
        ("2. klasa", "druga klasa"),
        ("w 21. wieku", "w dwudziestym pierwszym wieku"),
        ("na 1. miejscu", "na pierwszym miejscu"),
        // Hours: the feminine ordinal in the preposition's case
        ("12:30", "dwunasta trzydzieści"),
        ("o 7:30", "o siódmej trzydzieści"),
        ("o 15:00", "o piętnastej"),
        ("od 8:00 do 16:30", "od ósmej do szesnastej trzydzieści"),
        ("o 8.30", "o ósmej trzydzieści"),
        ("przed 10:00", "przed dziesiątą"),
        // Dates: the day and the year ordinals in the genitive, the month by
        // name; the nominative where the sentence names the day
        ("1.12.2026", "pierwszego grudnia dwa tysiące dwudziestego szóstego"),
        ("1 grudnia 2026 r.", "pierwszego grudnia dwa tysiące dwudziestego szóstego roku"),
        ("Dziś jest 1 grudnia", "Dziś jest pierwszy grudnia"),
        ("od 1 do 5 grudnia", "od pierwszego do piątego grudnia"),
        // Years and decades
        ("w 2026 r.", "w dwa tysiące dwudziestym szóstym roku"),
        ("od 2020 roku", "od dwa tysiące dwudziestego roku"),
        ("w roku 1989", "w roku tysiąc dziewięćset osiemdziesiątym dziewiątym"),
        ("do 2000 r.", "do dwutysięcznego roku"),
        ("lata 90.", "lata dziewięćdziesiąte."),
        ("w latach 80. ubiegłego wieku", "w latach osiemdziesiątych ubiegłego wieku"),
        // Telephone numbers, in their groups with the comma pause
        ("123 456 789", "sto dwadzieścia trzy, czterysta pięćdziesiąt sześć, siedemset osiemdziesiąt dziewięć"),
        ("123-456-789", "sto dwadzieścia trzy, czterysta pięćdziesiąt sześć, siedemset osiemdziesiąt dziewięć"),
        ("22 123 45 67", "dwadzieścia dwa, sto dwadzieścia trzy, czterdzieści pięć, sześćdziesiąt siedem"),
    ] {
        assert_eq!(plain(text), expected, "{text}");
    }
}

/// Abbreviations read as the words they stand for, in the preposition's case
/// (the Rada Języka Polskiego's rules 6.1-6.3; WSJP's entries of the
/// abbreviations), and Roman numerals read as ordinals
#[test]
fn abbreviations_and_roman_numerals() {
    let frontend = polish();
    let reader = NumberReader::new(Language::Polish);
    let read = |text: &str| {
        reader
            .convert_numbers(&frontend.rewrite_text(text))
            .replace(crate::text::marks::MINOR_BREAK_MARK, "")
            .split_whitespace()
            .collect::<Vec<_>>()
            .join(" ")
    };
    for (text, expected) in [
        // itd., itp., etc., odp. and doc. by their letters (RHVoice's list;
        // the maintainer's answer of 2026-12-02), the period kept only where
        // the sentence ends
        ("Np. kot, tzn. zwierzę, itd.", "Na przykład kot, to znaczy zwierzę, itd."),
        ("To jest m.in. dom itp. Potem", "To jest między innymi dom itp. Potem"),
        ("Książki, zeszyty etc. leżą tu.", "Książki, zeszyty etc leżą tu."),
        ("Rozmawiałam z doc. Kowalskim.", "Rozmawiałam z doc Kowalskim."),
        ("Pyt. 3, odp. Tak", "Pyt. trzy, odp. Tak"),
        ("Mieszkam na ul. Długiej 5.", "Mieszkam na ulicy Długiej pięć."),
        ("Spotkanie z prof. Nowakiem.", "Spotkanie z profesorem Nowakiem."),
        ("Idę do prof. Nowaka.", "Idę do profesora Nowaka."),
        ("Rozmawiałam z dr Anną Nowak.", "Rozmawiałam z doktor Anną Nowak."),
        ("ul. św. Jana", "ulica świętego Jana"),
        ("św. Anna", "święta Anna"),
        ("tzw. sztuczna inteligencja", "tak zwana sztuczna inteligencja"),
        ("o godz. 7:30", "o godzinie siódmej trzydzieści"),
        ("nr 5", "numer pięć"),
        ("ok. 5 osób", "około pięciu osób"),
        ("W XX wieku", "W dwudziestym wieku"),
        ("w XX w.", "w dwudziestym wieku"),
        ("II wojna światowa", "druga wojna światowa"),
        ("Jan Paweł II", "Jan Paweł drugi"),
        ("Jana Pawła II", "Jana Pawła drugiego"),
        ("w rozdziale III", "w rozdziale trzecim"),
        ("I wtedy", "I wtedy"),
        ("To jest ok.", "To jest ok."),
    ] {
        assert_eq!(read(text), expected, "{text}");
    }
    // AIDS is a word, [ajts] (WSJP 1876)
    assert_eq!(phones(&frontend, "AIDS"), "'ajts");
}

/// The names of the letters (SGJP; RJP 7.1; PWN 2012) and of the marks
/// when spelled (RJP; NVDA's Polish symbol table)
#[test]
fn the_names_of_letters_and_marks() {
    use super::words::{letter_name, spelled_name};
    for (letter, name) in
        [("v", "fau"), ("w", "wu"), ("y", "igrek"), ("j", "jot"), ("ż", "żet"), ("ź", "ziet"), ("ó", "u kreska")]
    {
        assert_eq!(letter_name(&chars(letter)), name, "{letter}");
    }
    for (mark, name) in
        [(".", "kropka"), (",", "przecinek"), ("-", "łącznik"), ("/", "ukośnik"), ("@", "małpa"), ("7", "siedem")]
    {
        assert_eq!(spelled_name(mark), Some(name), "{mark}");
    }
}

/// The names of the phones in the strings of the tests.
const NAMES: [&str; Ph::IPl as usize + 1] = [
    "_", "a", "e", "i", "o", "u", "@", "E", "O", "é", "ó", "ə", "w", "j", "v", "l", "lj", "m", "n", "nj", "ŋ", "r",
    "p", "b", "t", "d", "k", "g", "c", "ʣ", "č", "dž", "ć", "đ", "f", "s", "z", "š", "ž", "ɕ", "ʑ", "h", "ɣ", "y", "w̃",
    "j̃", "ś", "ź", "dz", "l", "l", "nj", "i",
];

/// The phones of a statement with a dot between any two, without the
/// stress: one sound dz, dž, đ apart from the two d.z, d.ž, d.ź.
fn separate(frontend: &Frontend, text: &str) -> String {
    let phones = read(frontend, text, Punctuation::Period).phones;
    phones.iter().map(|phone| NAMES[phone.ph as usize]).collect::<Vec<_>>().join(".")
}

/// The phones of a clause as text: words apart, ' before a stressed nucleus.
fn phones_of(utterance: &Utterance) -> String {
    let mut out = String::new();
    let mut word = None;
    for phone in &utterance.phones {
        if word != Some(phone.word) {
            if word.is_some() {
                out.push(' ');
            }
            word = Some(phone.word);
        }
        if phone.nucleus && phone.stressed {
            out.push('\'');
        }
        out.push_str(NAMES[phone.ph as usize]);
    }
    out
}

/// The phones of a statement, letters by their names.
fn phones(frontend: &Frontend, text: &str) -> String {
    phones_of(&read(frontend, text, Punctuation::Period))
}

/// The phones of a statement, letters by their sounds.
fn sounds(frontend: &Frontend, text: &str) -> String {
    phones_of(&frontend.process(&chars(text), Punctuation::Period, true))
}

/// The Polish letters are letters of the word: ą and ę do not end it, ó is
/// no o with an accent mark, ł, ń, ś, ź, ż are not folded to the letters of
/// another alphabet; written with combining marks they are the same letters
#[test]
fn the_polish_letters_are_letters_of_the_word() {
    let frontend = polish();
    for (text, expected) in [
        ("idę", "'idE"),
        ("łódź", "w'uć"),
        ("żółć", "ž'uwć"),
        ("źdźbło", "źđbw'O"),
        ("Ąę", "'Ow̃E"),
        ("ŁÓDŹ", "w'uć"),
        ("sa\u{328}d", "s'Ont"),
        ("s\u{301}wiat", "śfj'at"),
        ("z\u{307}aba", "ž'aba"),
        ("Z\u{307}O\u{301}L\u{301}", "ž'ul"),
    ] {
        assert_eq!(phones(&frontend, text), expected, "{text}");
    }
}

/// A word in capitals is a word when it can be a Polish word (its consonants
/// begin and end the words of SGJP; two letters and a word that begins with a
/// vowel only when they are a word of SGJP), and an acronym read by the names
/// of its letters, stressed on the last, when it cannot; the acronyms as WSJP
/// gives their pronunciation (ZUS [zus], VAT [wat], UFO [Ufo], GOPR [gopr],
/// TOPR [tOpr], EFTA [Efta]; USA [u-es-A], AGD [agieDE], OSP [o-es-pE], ONZ
/// [o-enzEt], PKO [pe-ka-O], UE [u-E], UJ [ujOt]) and Dunaj's examples of the
/// stress on the last letter (Zasady poprawnej wymowy polskiej, 2006, 19:
/// peesel PSL, pekape PKP, zetenpe ZNP, peteteka PTTK)
#[test]
fn a_word_in_capitals_is_a_word_or_an_acronym() {
    let frontend = polish();
    let words = |text: &str| read(&frontend, text, Punctuation::Period).phones.last().map_or(0, |phone| phone.word + 1);
    for text in [
        "BYŁ", "PRZY", "TRZY", "DRZWI", "PRZED", "SZKŁO", "WSTĘP", "ICH", "AKT", "OKO", "ALE", "EWA", "NA", "DO", "ŻE",
        "ON", "PAN", "ZUS", "PIT", "UFO", "NATO", "GOPR", "TOPR", "EFTA",
    ] {
        assert_eq!(words(text), 1, "{text} is a word");
        assert_eq!(phones(&frontend, text), phones(&frontend, &text.to_lowercase()), "{text}");
    }
    // v is read as w (VAT [wat])
    assert_eq!(phones(&frontend, "VAT"), "v'at");
    // The names of the letters, one stress on the last (PKP pe-ka-PE)
    assert_eq!(phones(&frontend, "PKP"), "pEkap'E");
    for text in [
        "PKO", "PZU", "NVDA", "HDMI", "USB", "USA", "AGD", "OSP", "ONZ", "ATM", "IT", "UJ", "SA", "SI", "KO", "PDF",
        "PSL", "ZNP", "PTTK",
    ] {
        let utterance = read(&frontend, text, Punctuation::Period);
        let stressed: Vec<_> = utterance.phones.iter().filter(|phone| phone.stressed).collect();
        assert_eq!(stressed.len(), 1, "{text}: {}", phones_of(&utterance));
        assert!(phones_of(&utterance).ends_with(|c: char| c != ' '), "{text}");
        // The names of the letters have more sounds than the letters
        assert!(utterance.phones.len() > text.len(), "{text} is spelled: {}", phones_of(&utterance));
    }
    // Letters whose names are their sounds (UE [u-E])
    assert_eq!(phones(&frontend, "UE"), "u'E");
    // Acronyms the patterns would read as words, by their letters (the
    // Polish tester, 2026-12-02; WSJP 1920 DNA deenA; RHVoice's list), and
    // the initialisms of RHVoice's list in small letters too, one stress on
    // the last letter; dna, a form of dno, is a word in small letters. The
    // names keep their own sounds, as RHVoice joins them (`lseq.foma`: USB
    // u-es-be, not u-ez-be; the maintainer's answer of 2026-12-02)
    for (text, expected) in [
        ("DNA", "dEEn'a"),
        ("NGO", "EngjE'O"),
        ("SSO", "EsEs'O"),
        ("CIA", "cEi'a"),
        ("usb", "uEsb'E"),
        ("USB", "uEsb'E"),
        ("ISBN", "iEsbE'En"),
        ("itd", "itEd'E"),
        ("odp", "OdEp'E"),
        ("nvda", "EnfawdE'a"),
        ("pzu", "pEzEt'u"),
        ("Pzu", "pEzEt'u"),
        ("dna", "dn'a"),
        ("PFRON", "p'EfrOn"),
        ("pfron", "p'EfrOn"),
        ("mBank", "Emb'aŋk"),
        ("mObywatel", "EmObyv'atEl"),
    ] {
        assert_eq!(phones(&frontend, text), expected, "{text}");
    }
    // Two acronyms written apart are two, each with its stress
    let two = read(&frontend, "PKO PZU", Punctuation::Period);
    assert_eq!(two.phones.iter().filter(|phone| phone.stressed).count(), 2, "{}", phones_of(&two));
}

/// The generated tables are sorted lines without empty ones, as
/// `text::table` looks them up
#[test]
fn the_tables_are_sorted() {
    for (name, table) in [
        ("onsets", include_str!("tables/onsets.txt")),
        ("codas", include_str!("tables/codas.txt")),
        ("short", include_str!("tables/short.txt")),
        ("mobile_guard", include_str!("tables/mobile_guard.txt")),
        ("numerals", include_str!("tables/numerals.txt")),
        ("nouns", include_str!("tables/nouns.txt")),
        ("prepositions", include_str!("tables/prepositions.txt")),
        ("units", include_str!("tables/units.txt")),
        ("ordinals", include_str!("tables/ordinals.txt")),
    ] {
        assert!(table.ends_with('\n') && !table.contains('\r'), "{name}");
        let lines: Vec<&str> = table.lines().collect();
        assert!(lines.iter().all(|line| !line.is_empty() && line.trim() == *line), "{name}");
        assert!(lines.windows(2).all(|pair| pair[0] < pair[1]), "{name} is not sorted");
    }
}

/// Polish has no syllabic r: a word without a vowel letter is spelled (krk,
/// which is a Croatian word)
#[test]
fn a_word_without_a_vowel_is_spelled() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "krk"), "kaErk'a");
    let croatian = Frontend::new(Language::Croatian);
    assert!(!phones_of(&read(&croatian, "krk", Punctuation::Period)).contains('a'));
}

/// w and z are prepositions of one consonant that lean on the next word,
/// also at the head of a clause with a capital and before nie or another
/// preposition; alone, or before a conjunction, they are letters
#[test]
fn w_and_z_lean_on_the_next_word() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "w domu"), "v d'Omu");
    assert_eq!(phones(&frontend, "W domu"), "v d'Omu");
    assert_eq!(phones(&frontend, "z tobą"), "s t'ObOw̃");
    assert_eq!(phones(&frontend, "w nie mniejszym"), "v njE mnj'Ejšym");
    assert_eq!(phones(&frontend, "z ponad stu"), "s p'Onat st'u");
    // Letters: alone and before a conjunction
    assert_eq!(phones(&frontend, "w"), "v'u");
    assert_eq!(phones(&frontend, "w i z"), "v'u i z'Et");
    // ... by its name in letter-sound mode too: Polish is spelled by names
    assert_eq!(sounds(&frontend, "litera w"), "lit'Era v'u");
    // www is three times the name of w, each with its stress
    assert_eq!(phones(&frontend, "www"), "v'u v'u v'u");
}

/// A letter alone is a word only where it is one (a, i, o, u)
#[test]
fn a_lone_letter_is_a_letter() {
    let frontend = polish();
    assert_eq!(phones(&frontend, "a"), "'a");
    assert_eq!(phones(&frontend, "y"), "'igrEk");
    assert_eq!(phones(&frontend, "ą"), "'Ow̃");
    // Every letter keeps its name in sound mode: Polish is spelled by the
    // names of its letters (the Polish tester, 2026-12-02: "be, gie, ka, fał;
    // z is zet"; `Rules::letter_sounds`)
    assert!(!frontend.letter_sounds());
    for text in ["litera q", "litera x", "litera v", "litera b", "Plan B", "litera z", "Wpisz ż", "A17"] {
        assert_eq!(sounds(&frontend, text), phones(&frontend, text), "{text}");
    }
    assert!(sounds(&frontend, "litera b").ends_with("b'E"));
    assert!(sounds(&frontend, "litera z").ends_with("z'Et"));
    assert_eq!(phones(&frontend, "v"), "f'aw", "v is fau, the tester's fał");
}

/// The sounds of the letters spelled alone: vowels as syllables, consonants
/// with a short vowel after them, the letters of loans none
#[test]
fn the_sounds_of_the_letters() {
    let frontend = polish();
    let sound = |letter: &str| phones_of(&frontend.letter_sound(&chars(letter)));
    assert_eq!(sound("ł"), "w'@");
    assert_eq!(sound("ż"), "ž'@");
    assert_eq!(sound("ś"), "ś'@");
    assert_eq!(sound("w"), "v'@");
    assert_eq!(sound("ó"), "'u");
    assert_eq!(sound("a"), "'a");
    for letter in ["q", "v", "x", ""] {
        assert!(frontend.letter_sound(&chars(letter)).phones.is_empty(), "{letter}");
    }
    // The letters of the Serbian and Croatian alphabets written with two
    // letters (Cyrillic љ, њ, џ) have their sounds and the names of the
    // letters they are written with
    assert_eq!(sound("lj"), "lj'@");
    assert_eq!(sound("nj"), "nj'@");
    assert_eq!(sound("dž"), "dž'@");
    assert_eq!(super::words::letter_name(&chars("lj")), "el jot");
    assert_eq!(super::words::letter_name(&chars("dž")), "de żet");
}

/// The classes of RHVoice's Polish rules (github.com/RHVoice/polish-src,
/// `g2p.foma` and `checktrans-tests.ini`; github.com/RHVoice/Polish,
/// `userdict/src/dict.txt`), which the Polish tester gave as the
/// specification (2026-12-02), as `apart.rs` reads them: with RHVoice's
/// contexts as written, by the maintainer's answer of 2026-12-02 ("for now,
/// apply the rules from RHVoice"); the source of a row is WSJP where it
/// agrees
#[test]
fn the_rules_of_rhvoice() {
    let frontend = polish();
    for (text, expected, source) in [
        // s before i: hard (I-20)
        ("sinus", "s.i.n.u.s", "WSJP 77957 [s-inus]"),
        ("cosinus", "c.O.s.i.n.u.s", "WSJP 90562 [kos-inus]"),
        ("silikon", "s.i.l.i.k.O.n", "WSJP 56341 [s-ilikon]"),
        ("silos", "s.i.l.O.s", "WSJP 56312 [s-ilos]"),
        ("sim", "s.i.m", "WSJP 96526 [s-im]"),
        ("singiel", "s.i.ŋ.g.j.E.l", "WSJP 44053 s-ingiel"),
        ("sinolog", "s.i.n.O.l.O.k", "WSJP 76857 [s-inolog]"),
        ("eliksir", "E.l.i.k.s.i.r", "WSJP 90652 [eliks-ir]"),
        ("sigma", "s.i.g.m.a", "RHVoice"),
        ("pleksiglas", "p.l.E.k.s.i.g.l.a.s", "RHVoice"),
        ("epsilon", "E.p.s.i.l.O.n", "RHVoice"),
        ("aksis", "a.k.s.i.s", "RHVoice"),
        ("aksisie", "a.k.s.i.ś.E", "RHVoice"),
        ("fortissimo", "f.O.r.t.i.s.s.i.m.O", "RHVoice"),
        ("pepsi", "p.E.p.s.i", "RHVoice"),
        ("sizal", "s.i.z.a.l", "RHVoice"),
        // ... and soft
        ("sina", "ś.i.n.a", "RHVoice"),
        ("silnik", "ś.i.l.nj.i.k", "RHVoice"),
        ("basista", "b.a.ś.i.s.t.a", "RHVoice"),
        ("nosiska", "n.O.ś.i.s.k.a", "RHVoice"),
        ("psiząb", "p.ś.i.z.O.m.p", "RHVoice"),
        // z before i: hard (I-20)
        ("ziścić", "z.i.ś.ć.i.ć", "WSJP 65243 [z-iścić]"),
        ("zintegrować", "z.i.n.t.E.g.r.O.v.a.ć", "WSJP 30103 [z-integrować]"),
        ("zignorować", "z.i.g.n.O.r.O.v.a.ć", "WSJP 32196 [z-ignorować]"),
        ("zimitować", "ź.i.m.i.t.O.v.a.ć", "RHVoice: zim before i, against WSJP 100954 [z-imitować]"),
        ("niezintegrowany", "nj.E.z.i.n.t.E.g.r.O.v.a.n.y", "RHVoice"),
        ("Zimbabwe", "z.i.m.b.a.b.v.E", "RHVoice"),
        ("zin", "z.i.n", "RHVoice"),
        ("zip", "z.i.p", "the Polish tester: zip stays zip"),
        ("bezimienny", "b.E.z.i.m.j.E.n.n.y", "WSJP 8361 [bez-imjenny]"),
        ("bezideowy", "b.E.z.i.d.E.O.v.y", "WSJP 52666 [bez-ideowy]"),
        ("dezintegracja", "d.E.z.i.n.t.E.g.r.a.c.j.a", "WSJP 60999 [dez-integracja]"),
        ("rozigrany", "r.O.z.i.g.r.a.n.y", "RHVoice"),
        ("mozilla", "m.O.z.i.l.l.a", "RHVoice"),
        ("muezin", "m.u.E.z.i.n", "WSJP 53187 [mu-E-z-in]"),
        ("Zanzibar", "z.a.n.z.i.b.a.r", "RHVoice"),
        ("nazir", "n.a.z.i.r", "RHVoice"),
        // ... and soft
        ("zima", "ź.i.m.a", "RHVoice"),
        ("zimie", "ź.i.m.j.E", "RHVoice"),
        ("Zimiński", "ź.i.m.i.j̃.s.k.i", "RHVoice: zim before i"),
        ("Zimecki", "z.i.m.E.c.k.i", "RHVoice: zim before e"),
        ("zipie", "ź.i.p.j.E", "RHVoice: the verb zipać"),
        ("zipań", "ź.i.p.a.nj", "RHVoice: the verb zipać"),
        ("zipmy", "ź.i.p.m.y", "RHVoice: the verb zipać"),
        ("Zipf", "z.i.p.f", "the Polish tester's zip"),
        ("Zinkiewicz", "z.i.ŋ.k.j.E.v.i.č", "RHVoice: zin"),
        ("Roziński", "r.O.z.i.j̃.s.k.i", "RHVoice: rozi"),
        ("Bezia", "b.E.z.i.a", "RHVoice: the i a vowel"),
        ("bezik", "b.E.ź.i.k", "RHVoice"),
        // RHVoice's contexts as written (the maintainer's answer of
        // 2026-12-02), where the first port had narrowed them
        ("nasilicie", "n.a.s.i.l.i.ć.E", "RHVoice: silic"),
        ("Silicki", "s.i.l.i.c.k.i", "RHVoice: silic"),
        ("wyssij", "v.y.s.s.i.j", "RHVoice: s-si"),
        ("Krzesisław", "k.š.E.s.i.s.w.a.f", "RHVoice: sis"),
        ("marksizuj", "m.a.r.k.s.i.z.u.j", "RHVoice: siz"),
        ("Simiński", "s.i.m.i.j̃.s.k.i", "RHVoice: sim at the head"),
        ("kazirodztwo", "k.a.ź.i.r.O.c.t.f.O", "RHVoice"),
        ("godzilla", "g.O.đ.i.l.l.a", "RHVoice"),
        // dz, dź, dż across a prefix (I-21)
        ("odznaka", "O.d.z.n.a.k.a", "WSJP 31144 [od-znaka]"),
        ("nieodzowny", "nj.E.O.d.z.O.v.n.y", "RHVoice"),
        ("nadzór", "n.a.d.z.u.r", "WSJP 27318 [nad-zór]"),
        ("nadzorca", "n.a.d.z.O.r.c.a", "WSJP 71905 [nad-zorca]"),
        ("podzbiór", "p.O.d.z.b.j.u.r", "WSJP 56513 [pod-zbiór]"),
        ("podzespół", "p.O.d.z.E.s.p.u.w", "WSJP 28565 [pod-zespuł]"),
        ("podzamcze", "p.O.d.z.a.m.č.E", "WSJP 56512 [pod-zamcze]"),
        ("podzwrotnikowy", "p.O.d.z.v.r.O.t.nj.i.k.O.v.y", "RHVoice"),
        ("przedzawałowy", "p.š.E.d.z.a.v.a.w.O.v.y", "RHVoice"),
        ("nadziemny", "n.a.d.ź.E.m.n.y", "RHVoice"),
        ("śródziemny", "ś.r.u.d.ź.E.m.n.y", "WSJP 88508 [śród-ziemny]"),
        ("odziębić", "O.d.ź.E.m.b.i.ć", "WSJP 122618 [od-ziębić]"),
        ("odziomek", "O.d.ź.O.m.E.k", "WSJP 103612 [od-ziomek]"),
        ("podziomek", "p.O.d.ź.O.m.E.k", "WSJP 126300 [pod-ziomek]"),
        ("odzipnąć", "O.d.ź.i.p.n.O.nj.ć", "RHVoice"),
        ("budżet", "b.u.d.ž.E.t", "WSJP 38872 [bud-żet]"),
        ("odżywka", "O.d.ž.y.f.k.a", "WSJP 36886 [od-żyfka]"),
        ("odżałować", "O.d.ž.a.w.O.v.a.ć", "WSJP 67811 [od-żałować]"),
        ("podżegać", "p.O.d.ž.E.g.a.ć", "WSJP 67199 [pod-żegać]"),
        ("nadżerka", "n.a.d.ž.E.r.k.a", "RHVoice"),
        ("skądże", "s.k.O.n.d.ž.E", "RHVoice"),
        // ... and one sound
        ("odzież", "O.đ.E.š", "RHVoice"),
        ("nadzieja", "n.a.đ.E.j.a", "RHVoice"),
        ("nadzy", "n.a.dz.y", "RHVoice"),
        ("podzielić", "p.O.đ.E.l.i.ć", "RHVoice"),
        ("podzwonić", "p.O.dz.v.O.nj.i.ć", "RHVoice"),
        ("odzwonić", "O.d.z.v.O.nj.i.ć", "RHVoice: od-z"),
        ("przedział", "p.š.E.đ.a.w", "RHVoice"),
        ("menadżer", "m.E.n.a.dž.E.r", "WSJP 18366 [menadżer]"),
        ("Szewardnadze", "š.E.v.a.r.d.n.a.dz.E", "RHVoice"),
        // rz as r and z (I-21)
        ("zamarzać", "z.a.m.a.r.z.a.ć", "WSJP 30712 [zamar-zać]"),
        ("rozmarzać", "r.O.z.m.a.r.z.a.ć", "WSJP 123355 [rozmar-zać]"),
        ("przymarzać", "p.š.y.m.a.r.z.a.ć", "WSJP 91503 [przymar-zać]"),
        ("odmarzać", "O.d.m.a.r.z.a.ć", "WSJP 54109 [odmar-zać]"),
        ("zmarzły", "z.m.a.r.z.w.y", "RHVoice"),
        ("mierzić", "m.j.E.r.ź.i.ć", "WSJP 111817 [mier-zić]"),
        ("obmierzły", "O.b.m.j.E.r.z.w.y", "WSJP 111815 [obmier-zły]"),
        ("erzac", "E.r.z.a.c", "RHVoice"),
        ("superzdrowy", "s.u.p.E.r.z.d.r.O.v.y", "RHVoice"),
        // ... and ż
        ("marzenie", "m.a.ž.E.nj.E", "RHVoice"),
        ("kałamarza", "k.a.w.a.m.a.ž.a", "RHVoice"),
        ("Kaczmarza", "k.a.č.m.a.r.z.a", "RHVoice: ma-rz-a"),
        ("umarzać", "u.m.a.ž.a.ć", "RHVoice"),
        ("marzanna", "m.a.ž.a.n.n.a", "RHVoice"),
        ("mierzy", "m.j.E.ž.y", "RHVoice"),
        ("rycerzach", "r.y.c.E.ž.a.h", "RHVoice"),
        ("Superze", "s.u.p.E.r.z.E", "RHVoice: super-z"),
        // qu, x, przy-
        ("quorum", "k.f.O.r.u.m", "RHVoice's dict.txt"),
        ("quiz", "k.u.u.i.s", "RHVoice: q is ku"),
        ("aqua", "a.k.f.a", "RHVoice's dict.txt"),
        ("Quebec", "k.u.u.E.b.E.c", "RHVoice: q is ku"),
        ("Iraq", "i.r.a.k.u", "RHVoice: q is ku"),
        ("statua", "s.t.a.t.u.w.a", "RHVoice: u a at the end"),
        ("statuy", "s.t.a.t.u.w.y", "RHVoice: u y at the end"),
        ("Kliem", "k.l.i.j.E.m", "RHVoice: klie"),
        ("fixie", "f.i.k.ś.E", "RHVoice"),
        ("przyimek", "p.š.y.i.m.E.k", "RHVoice"),
        // The lexicon
        ("klient", "k.l.i.j.E.n.t", "WSJP 19328 [klijent]"),
        ("designer", "d.i.z.a.j.n.E.r", "WSJP 53724 [dizajner]"),
        ("franchising", "f.r.a.n.č.a.j.z.i.ŋ.k", "WSJP 72285 [franczajz-iŋk]"),
        ("quad", "k.u.u.a.t", "RHVoice's checktrans-tests.ini"),
        ("quasi", "k.f.a.z.i", "RHVoice"),
        ("quasimoda", "k.f.a.z.i.m.O.d.a", "RHVoice: quasi in a word"),
        ("colloquia", "c.O.l.l.O.k.u.u.j.a", "RHVoice: q is ku, the i a j"),
        ("siesta", "s.j.E.s.t.a", "RHVoice"),
        ("sitar", "s.i.t.a.r", "RHVoice"),
        ("sitarze", "s.i.t.a.ž.E", "RHVoice's dict.txt"),
        ("silosie", "s.i.l.O.ś.E", "RHVoice's dict.txt"),
    ] {
        assert_eq!(separate(&frontend, text), expected, "{text} ({source})");
    }
    // statua on the second syllable from the end, statuwa (RHVoice; the
    // maintainer's answer of 2026-12-02 against WSJP 39300 [stAtua])
    assert_eq!(stresses(&frontend, "statua statuy statuami"), [2, 2, 2], "RHVoice");
    assert_eq!(stresses(&frontend, "klient klienta"), [2, 2], "WSJP 19328 [klijent]");
}

/// The phones of a statement with a dot between any two and ʲ after a
/// softened one (`Phone::palatalized`).
fn softened(frontend: &Frontend, text: &str) -> String {
    let phones = read(frontend, text, Punctuation::Period).phones;
    phones
        .iter()
        .map(|phone| format!("{}{}", NAMES[phone.ph as usize], if phone.palatalized { "ʲ" } else { "" }))
        .collect::<Vec<_>>()
        .join(".")
}

/// The tester's report of 2026-12-02: l, t, d, s, z before i were not
/// softened (klient: "a soft l, but not the Croatian lj"). Polish softens
/// every consonant before i (Stolarski 2010; PolFon: [lʲ] lis, [tʲ] tir),
/// the hard si, zi of loans included (WSJP, Zasady § 2.5: [s-inus] is
/// zmiękczona, not ś); a j written as j softens nothing (zjazd), and the
/// soft ń, ś, ź, ć, dź are marked before a vowel (also before i since the
/// next test).
#[test]
fn l_t_d_s_z_before_i_are_softened_2026_12_02() {
    let frontend = polish();
    for (text, expected) in [
        ("lis", "lʲ.i.s"),
        ("las", "l.a.s"),
        ("klient", "k.lʲ.i.j.E.n.t"),
        ("linia", "lʲ.i.njʲ.a"),
        ("bilet", "bʲ.i.l.E.t"),
        ("Julia", "j.u.lʲ.j.a"),
        ("tir", "tʲ.i.r"),
        ("tak", "t.a.k"),
        ("gratis", "g.r.a.tʲ.i.s"),
        ("radio", "r.a.dʲ.j.O"),
        ("dinozaur", "dʲ.i.n.O.z.a.w.r"),
        ("sinus", "sʲ.i.n.u.s"),
        ("zip", "zʲ.i.p"),
        ("zjazd", "z.j.a.s.t"),
        ("siano", "śʲ.a.n.O"),
        ("ziemia", "źʲ.E.mʲ.j.a"),
        ("ciało", "ćʲ.a.w.O"),
        ("nie", "njʲ.E"),
        ("koń", "k.O.nj"),
        ("cicho", "ćʲ.i.h.O"),
        ("kino", "k.i.n.O"),
    ] {
        assert_eq!(softened(&frontend, text), expected, "{text}");
    }
}

/// The maintainer's report of 2026-12-02 ("no difference in klient";
/// compare with eSpeak NG's phonemes): the soft ń, ś, ź, ć, dź are marked
/// before i too, so that the builder starts the i after ś, ź, ć, dź as
/// eSpeak's palatals do and keeps it level after ń; at the end of a word and
/// before a consonant they are not (koń, dzień, gęś).
#[test]
fn soft_consonants_are_marked_before_i_too_2026_12_02() {
    let frontend = polish();
    for (text, expected) in [
        ("nic", "njʲ.i.c"),
        ("nimi", "njʲ.i.mʲ.i"),
        ("siła", "śʲ.i.w.a"),
        ("zima", "źʲ.i.m.a"),
        ("cisza", "ćʲ.i.š.a"),
        ("dziki", "đʲ.i.k.i"),
        ("niebo", "njʲ.E.b.O"),
        ("dzień", "đʲ.E.nj"),
        ("koń", "k.O.nj"),
    ] {
        assert_eq!(softened(&frontend, text), expected, "{text}");
    }
    // the Polish i, ń and l are phones of their own, fronter than the
    // Croatian i and nj (Olaf of Lingua Libre: i 2349 Hz; eSpeak NG: 2320)
    let (ipl, i, njpl, nj) = (Ph::IPl.def(), Ph::I.def(), Ph::NjPl.def(), Ph::Nj.def());
    assert!(ipl.f[1] > i.f[1] + 150.0 && ipl.f[2] > i.f[2] + 150.0, "the Polish i");
    assert!((njpl.f[1] - ipl.f[1]).abs() < 50.0 && njpl.f[1] > nj.f[1] + 400.0, "the murmur of ń at the i");
}

/// The maintainer's decision of 2026-12-02, after the comparison with eSpeak
/// NG, Zosia and Olaf (their i after p and f starts at its full height):
/// p, b, m, f and w are softened before i and before the j an i makes, where
/// Polish softens the labials (Stolarski 2010, pp. 164-165; *Encyklopedia
/// języka polskiego* 1991, p. 332). A devoiced w is an f (kwiat), a y
/// softens nothing (być, pył), nor does a j written as j (objazd).
#[test]
fn labials_before_i_are_softened_2026_12_02() {
    let frontend = polish();
    for (text, expected) in [
        ("pić", "pʲ.i.ć"),
        ("pies", "pʲ.j.E.s"),
        ("bić", "bʲ.i.ć"),
        ("biały", "bʲ.j.a.w.y"),
        ("miły", "mʲ.i.w.y"),
        ("miasto", "mʲ.j.a.s.t.O"),
        ("film", "fʲ.i.l.m"),
        ("fiołek", "fʲ.j.O.w.E.k"),
        ("wino", "vʲ.i.n.O"),
        ("wiara", "vʲ.j.a.r.a"),
        ("kwiat", "k.fʲ.j.a.t"),
        ("być", "b.y.ć"),
        ("pył", "p.y.w"),
        ("objazd", "O.b.j.a.s.t"),
        ("mama", "m.a.m.a"),
    ] {
        assert_eq!(softened(&frontend, text), expected, "{text}");
    }
}
